/// Multi-format model inference via mistral.rs
use std::path::Path;
use std::sync::Arc;
use anyhow::Result;
use candle_core::Device;
use indexmap::IndexMap;
use mistralrs_core::{
    DefaultSchedulerMethod, DeviceMapMetadata, DeviceMapSetting, GGMLLoaderBuilder,
    GGMLSpecificConfig, GGUFLoaderBuilder, GGUFSpecificConfig, Loader, MessageContent, MistralRs,
    MistralRsBuilder, ModelDType, NormalLoaderBuilder, NormalRequest, NormalSpecificConfig,
    Request, RequestMessage, Response, SamplingParams, SchedulerConfig, TokenSource,
};
use either::Either;
use tokio::sync::mpsc::channel;

#[derive(Debug, Clone)]
pub struct GenerateParams {
    pub n_predict: usize,
    pub temperature: f64,
    pub top_p: f64,
    pub top_k: usize,
    pub repetition_penalty: f32,
    pub system_prompt: Option<String>,
}

impl Default for GenerateParams {
    fn default() -> Self {
        Self {
            n_predict: 512,
            temperature: 0.7,
            top_p: 0.9,
            top_k: 40,
            repetition_penalty: 1.1,
            system_prompt: None,
        }
    }
}

pub struct Model {
    pipeline: Arc<MistralRs>,
    format: ModelFormat,
}

impl Model {
    pub fn load(model_path: &Path, tok_model_id: Option<&str>) -> Result<Self> {
        let format = ModelFormat::from_path(model_path);

        if !format.is_supported() {
            let ext = model_path.extension().and_then(|e| e.to_str()).unwrap_or("unknown");
            anyhow::bail!("Unsupported model format: .{}", ext);
        }

        let dir = model_path.parent().and_then(|p| p.to_str()).unwrap_or(".").to_string();
        let filename = model_path.file_name().and_then(|f| f.to_str()).unwrap_or("").to_string();

        let loader: Box<dyn Loader> = match format {
            ModelFormat::GGUF => GGUFLoaderBuilder::new(
                None, tok_model_id.map(str::to_string), dir, vec![filename],
                GGUFSpecificConfig { topology: None }, false, None,
            ).build(),
            ModelFormat::GGML => GGMLLoaderBuilder::new(
                GGMLSpecificConfig { gqa: 1, topology: None },
                None, None, tok_model_id.map(str::to_string), dir, filename, false, None,
            ).build(),
            _ => NormalLoaderBuilder::new(
                NormalSpecificConfig::default(), None, None,
                tok_model_id.map(str::to_string), false, None,
            ).build(None)?,
        };

        let device = Device::Cpu;
        let pipeline = loader.load_model_from_hf(
            None, TokenSource::None, &ModelDType::Auto, &device, false,
            DeviceMapSetting::Map(DeviceMapMetadata::dummy()), None, None,
        )?;

        let mistral = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(
                MistralRsBuilder::new(
                    pipeline,
                    SchedulerConfig::DefaultScheduler {
                        method: DefaultSchedulerMethod::Fixed(1.try_into().unwrap()),
                    },
                    false, None,
                ).build(),
            )
        });

        Ok(Self { pipeline: mistral, format })
    }

    pub fn format(&self) -> ModelFormat { self.format }

    fn sampling(params: &GenerateParams) -> SamplingParams {
        SamplingParams {
            temperature: Some(params.temperature),
            top_p: Some(params.top_p),
            top_k: Some(params.top_k),
            repetition_penalty: Some(params.repetition_penalty),
            max_len: Some(params.n_predict),
            top_n_logprobs: 0,
            n_choices: 1,
            frequency_penalty: None,
            presence_penalty: None,
            min_p: None,
            stop_toks: None,
            logits_bias: None,
            dry_params: None,
        }
    }

    fn build_prompt(prompt: &str) -> RequestMessage {
        RequestMessage::Completion {
            text: prompt.to_string(),
            echo_prompt: false,
            best_of: None,
        }
    }

    pub async fn generate(&self, prompt: &str, params: &GenerateParams) -> Result<String> {
        let (tx, mut rx) = channel(32);

        let req = Request::Normal(Box::new(NormalRequest {
            id: 0,
            messages: Self::build_prompt(prompt),
            sampling_params: Self::sampling(params),
            response: tx,
            return_logprobs: false,
            is_streaming: false,
            constraint: mistralrs_core::Constraint::None,
            suffix: None,
            tool_choice: None,
            tools: None,
            logits_processors: None,
            return_raw_logits: false,
            web_search_options: None,
            model_id: None,
            truncate_sequence: false,
        }));

        self.pipeline.get_sender(None)?.send(req).await?;

        let mut result = String::new();
        while let Some(resp) = rx.recv().await {
            match resp {
                Response::CompletionDone(c) => {
                    for choice in c.choices {
                        result.push_str(&choice.text);
                    }
                    break;
                }
                Response::CompletionChunk(c) => {
                    for choice in c.choices {
                        result.push_str(&choice.text);
                    }
                }
                Response::CompletionModelError(msg, _) => {
                    return Err(anyhow::anyhow!("Model error: {msg}"));
                }
                Response::InternalError(e) | Response::ValidationError(e) => {
                    return Err(anyhow::anyhow!("{e}"));
                }
                _ => {}
            }
        }
        Ok(result)
    }

    /// Send a multi-turn conversation and stream the assistant reply token by token.
    /// `history` is a slice of `(role, content)` pairs — roles should be `"user"`,
    /// `"assistant"`, or `"system"`. The caller is responsible for appending the
    /// returned reply to history before the next turn.
    pub async fn chat_stream<F>(
        &self,
        history: &[(String, String)],
        params: &GenerateParams,
        mut on_token: F,
    ) -> Result<String>
    where
        F: FnMut(&str),
    {
        let messages: Vec<IndexMap<String, MessageContent>> = history
            .iter()
            .map(|(role, content)| {
                let mut m = IndexMap::new();
                m.insert("role".to_string(), Either::Left(role.clone()));
                m.insert("content".to_string(), Either::Left(content.clone()));
                m
            })
            .collect();

        let (tx, mut rx) = channel(32);

        let req = Request::Normal(Box::new(NormalRequest {
            id: 0,
            messages: RequestMessage::Chat {
                messages,
                enable_thinking: None,
                reasoning_effort: None,
            },
            sampling_params: Self::sampling(params),
            response: tx,
            return_logprobs: false,
            is_streaming: true,
            constraint: mistralrs_core::Constraint::None,
            suffix: None,
            tool_choice: None,
            tools: None,
            logits_processors: None,
            return_raw_logits: false,
            web_search_options: None,
            model_id: None,
            truncate_sequence: false,
        }));

        self.pipeline.get_sender(None)?.send(req).await?;

        let mut full_reply = String::new();
        while let Some(resp) = rx.recv().await {
            match resp {
                Response::Chunk(c) => {
                    for choice in c.choices {
                        if let Some(text) = choice.delta.content {
                            on_token(&text);
                            full_reply.push_str(&text);
                        }
                    }
                }
                Response::Done(_) => break,
                Response::ModelError(msg, _) => return Err(anyhow::anyhow!("Model error: {msg}")),
                Response::InternalError(e) | Response::ValidationError(e) => {
                    return Err(anyhow::anyhow!("{e}"))
                }
                _ => {}
            }
        }
        Ok(full_reply)
    }

    pub async fn stream<F>(&self, prompt: &str, params: &GenerateParams, mut on_token: F) -> Result<()>
    where F: FnMut(&str) {
        let (tx, mut rx) = channel(32);

        let mut req = NormalRequest {
            id: 0,
            messages: Self::build_prompt(prompt),
            sampling_params: Self::sampling(params),
            response: tx,
            return_logprobs: false,
            is_streaming: true,
            constraint: mistralrs_core::Constraint::None,
            suffix: None,
            tool_choice: None,
            tools: None,
            logits_processors: None,
            return_raw_logits: false,
            web_search_options: None,
            model_id: None,
            truncate_sequence: false,
        };

        self.pipeline.get_sender(None)?.send(Request::Normal(Box::new(req))).await?;

        while let Some(resp) = rx.recv().await {
            match resp {
                Response::CompletionChunk(c) => {
                    for choice in c.choices {
                        on_token(&choice.text);
                    }
                }
                Response::CompletionDone(_) => break,
                Response::CompletionModelError(msg, _) => {
                    return Err(anyhow::anyhow!("Model error: {msg}"));
                }
                Response::InternalError(e) | Response::ValidationError(e) => {
                    return Err(anyhow::anyhow!("{e}"));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFormat {
    GGUF, GGML, Safetensors, PyTorch, GPTQ, AWQ, Checkpoint, EXL2, MLX, Config, Unknown,
}

impl ModelFormat {
    pub fn from_path(path: &Path) -> Self {
        match path.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).unwrap_or_default().as_str() {
            "gguf" => ModelFormat::GGUF,
            "ggml" => ModelFormat::GGML,
            "safetensors" => ModelFormat::Safetensors,
            "bin" | "pt" => ModelFormat::PyTorch,
            "gptq" => ModelFormat::GPTQ,
            "awq" => ModelFormat::AWQ,
            "ckpt" => ModelFormat::Checkpoint,
            "exl2" => ModelFormat::EXL2,
            "mlx" => ModelFormat::MLX,
            "json" => ModelFormat::Config,
            _ => ModelFormat::Unknown,
        }
    }

    pub fn is_supported(&self) -> bool {
        matches!(self, ModelFormat::GGUF | ModelFormat::GGML | ModelFormat::Safetensors 
            | ModelFormat::PyTorch | ModelFormat::GPTQ | ModelFormat::AWQ | ModelFormat::Checkpoint)
    }

    pub fn name(&self) -> &'static str {
        match self {
            ModelFormat::GGUF => "GGUF",
            ModelFormat::GGML => "GGML",
            ModelFormat::Safetensors => "Safetensors",
            ModelFormat::PyTorch => "PyTorch",
            ModelFormat::GPTQ => "GPTQ",
            ModelFormat::AWQ => "AWQ",
            ModelFormat::Checkpoint => "Checkpoint",
            ModelFormat::EXL2 => "EXL2",
            ModelFormat::MLX => "MLX",
            ModelFormat::Config => "Config",
            ModelFormat::Unknown => "Unknown",
        }
    }
}