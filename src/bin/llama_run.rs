/// CLI entry point — mirrors `llama-run` from the original C++ tools.
///
/// Usage:
///   cargo run --bin llama-run -- \
///       --model   /path/to/model.gguf \
///       --prompt  "¿Cuál es la capital de México?" \
///       [--tok-model-id  "mistralai/Mistral-7B-Instruct-v0.1"] \
///       [--n-predict 512] [--temp 0.7] [--top-p 0.9] [--stream]
use anyhow::Result;
use llama_cpp::inference::{GenerateParams, Model};
use llama_cpp::gpu_info;
use std::io::Write;
use std::path::PathBuf;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> Result<()> {
    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,mistralrs_core=info")),
        )
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = std::env::args().collect();

    let mut model_path: Option<PathBuf> = None;
    let mut tok_model_id: Option<String> = None;
    let mut prompt = String::from("Hello!");
    let mut params = GenerateParams::default();
    let mut stream = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--model" | "-m" => { i += 1; model_path = Some(PathBuf::from(&args[i])); }
            "--tok-model-id" => { i += 1; tok_model_id = Some(args[i].clone()); }
            "--prompt" | "-p" => { i += 1; prompt = args[i].clone(); }
            "--n-predict" | "-n" => { i += 1; params.n_predict = args[i].parse()?; }
            "--temp" => { i += 1; params.temperature = args[i].parse()?; }
            "--top-p" => { i += 1; params.top_p = args[i].parse()?; }
            "--top-k" => { i += 1; params.top_k = args[i].parse()?; }
            "--repeat-penalty" => { i += 1; params.repetition_penalty = args[i].parse()?; }
            "--system" | "-s" => { i += 1; params.system_prompt = Some(args[i].clone()); }
            "--stream" => stream = true,
            _ => {}
        }
        i += 1;
    }

    let model_path = model_path.ok_or_else(|| anyhow::anyhow!("--model is required"))?;

    gpu_info::print_report(&gpu_info::detect());
    eprintln!();
    eprintln!("Loading: {}", model_path.display());
    let model = Model::load(&model_path, tok_model_id.as_deref())?;
    eprintln!("Ready.\n");

    if stream {
        model.stream(&prompt, &params, |tok| {
            print!("{tok}");
            let _ = std::io::stdout().flush();
        }).await?;
        println!();
    } else {
        let output = model.generate(&prompt, &params).await?;
        println!("{output}");
    }

    Ok(())
}
