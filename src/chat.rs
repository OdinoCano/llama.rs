#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LlmChatTemplate {
    ChatML = 0,
    Llama2 = 1,
    Llama2Sys = 2,
    Llama2SysBOS = 3,
    Llama2SysStrip = 4,
    MistralV1 = 5,
    MistralV3 = 6,
    MistralV3Tekken = 7,
    MistralV7 = 8,
    MistralV7Tekken = 9,
    Phi3 = 10,
    Phi4 = 11,
    Falcon3 = 12,
    Zephyr = 13,
    Monarch = 14,
    Gemma = 15,
    Orion = 16,
    OpenChat = 17,
    Vicuna = 18,
    VicunaOrca = 19,
    DeepSeek = 20,
    DeepSeek2 = 21,
    DeepSeek3 = 22,
    DeepSeekOcr = 23,
    CommandR = 24,
    Llama3 = 25,
    ChatGLM3 = 26,
    ChatGLM4 = 27,
    GLMEdge = 28,
    MiniCPM = 29,
    ExaOne3 = 30,
    ExaOne4 = 31,
    ExaOneMoe = 32,
    RwkvWorld = 33,
    Granite3X = 34,
    Granite40 = 35,
    Gigachat = 36,
    Megrez = 37,
    Yandex = 38,
    Bailing = 39,
    BailingThink = 40,
    Bailing2 = 41,
    Llama4 = 42,
    Smolvlm = 43,
    Dots1 = 44,
    HunyuanMoe = 45,
    OpenAIMoe = 46,
    HunyuanDense = 47,
    HunyuanOcr = 48,
    KimiK2 = 49,
    SeedOss = 50,
    Grok2 = 51,
    PanguEmbed = 52,
    SolarOpen = 53,
    Unknown = 54,
}

#[derive(Debug, Clone)]
pub struct LlamaChatMessage {
    pub role: String,
    pub content: String,
}

pub fn llm_chat_template_from_str(name: &str) -> LlmChatTemplate {
    match name.to_lowercase().as_str() {
        "chatml" => LlmChatTemplate::ChatML,
        "llama2" | "llama-2" => LlmChatTemplate::Llama2,
        "llama2_sys" | "llama-2-sys" => LlmChatTemplate::Llama2Sys,
        "llama2_sys_bos" | "llama-2-sys-bos" => LlmChatTemplate::Llama2SysBOS,
        "llama2_sys_strip" | "llama-2-sys-strip" => LlmChatTemplate::Llama2SysStrip,
        "mistral_v1" | "mistral-v1" => LlmChatTemplate::MistralV1,
        "mistral_v3" | "mistral-v3" => LlmChatTemplate::MistralV3,
        "mistral_v3_tekken" | "mistral-v3-tekken" => LlmChatTemplate::MistralV3Tekken,
        "mistral_v7" | "mistral-v7" => LlmChatTemplate::MistralV7,
        "mistral_v7_tekken" | "mistral-v7-tekken" => LlmChatTemplate::MistralV7Tekken,
        "phi_3" | "phi-3" => LlmChatTemplate::Phi3,
        "phi_4" | "phi-4" => LlmChatTemplate::Phi4,
        "falcon_3" | "falcon-3" => LlmChatTemplate::Falcon3,
        "zephyr" => LlmChatTemplate::Zephyr,
        "monarch" => LlmChatTemplate::Monarch,
        "gemma" => LlmChatTemplate::Gemma,
        "orion" => LlmChatTemplate::Orion,
        "openchat" => LlmChatTemplate::OpenChat,
        "vicuna" => LlmChatTemplate::Vicuna,
        "vicuna_orca" => LlmChatTemplate::VicunaOrca,
        "deepseek" => LlmChatTemplate::DeepSeek,
        "deepseek_2" | "deepseek-2" => LlmChatTemplate::DeepSeek2,
        "deepseek_3" | "deepseek-3" => LlmChatTemplate::DeepSeek3,
        "deepseek_ocr" => LlmChatTemplate::DeepSeekOcr,
        "command_r" | "command-r" => LlmChatTemplate::CommandR,
        "llama3" | "llama-3" => LlmChatTemplate::Llama3,
        "chatglm3" | "chatglm-3" => LlmChatTemplate::ChatGLM3,
        "chatglm4" | "chatglm-4" => LlmChatTemplate::ChatGLM4,
        "glmedge" => LlmChatTemplate::GLMEdge,
        "minicpm" => LlmChatTemplate::MiniCPM,
        "exaone_3" | "exaone-3" => LlmChatTemplate::ExaOne3,
        "exaone_4" | "exaone-4" => LlmChatTemplate::ExaOne4,
        "exaone_moe" => LlmChatTemplate::ExaOneMoe,
        "rwkv_world" => LlmChatTemplate::RwkvWorld,
        "granite_3_x" | "granite-3-x" => LlmChatTemplate::Granite3X,
        "granite_4_0" | "granite-4-0" => LlmChatTemplate::Granite40,
        "gigachat" => LlmChatTemplate::Gigachat,
        "megrez" => LlmChatTemplate::Megrez,
        "yandex" => LlmChatTemplate::Yandex,
        "bailing" => LlmChatTemplate::Bailing,
        "bailing_think" => LlmChatTemplate::BailingThink,
        "bailing2" => LlmChatTemplate::Bailing2,
        "llama4" | "llama-4" => LlmChatTemplate::Llama4,
        "smolvlm" => LlmChatTemplate::Smolvlm,
        "dots1" => LlmChatTemplate::Dots1,
        "hunyuan_moe" | "hunyuan-moe" => LlmChatTemplate::HunyuanMoe,
        "openai_moe" | "openai-moe" => LlmChatTemplate::OpenAIMoe,
        "hunyuan_dense" | "hunyuan-dense" => LlmChatTemplate::HunyuanDense,
        "hunyuan_ocr" => LlmChatTemplate::HunyuanOcr,
        "kimi_k2" | "kimi-k2" => LlmChatTemplate::KimiK2,
        "seed_oss" | "seed-oss" => LlmChatTemplate::SeedOss,
        "grok_2" | "grok-2" => LlmChatTemplate::Grok2,
        "pangu_embed" | "pangu-embed" => LlmChatTemplate::PanguEmbed,
        "solar_open" | "solar-open" => LlmChatTemplate::SolarOpen,
        _ => LlmChatTemplate::Unknown,
    }
}

pub fn llm_chat_detect_template(tmpl: &str) -> LlmChatTemplate {
    let tmpl_lower = tmpl.to_lowercase();
    if tmpl_lower.contains("chatml") {
        LlmChatTemplate::ChatML
    } else if tmpl_lower.contains("llama3") || tmpl_lower.contains("llama 3") {
        LlmChatTemplate::Llama3
    } else if tmpl_lower.contains("llama2") || tmpl_lower.contains("llama 2") {
        LlmChatTemplate::Llama2
    } else if tmpl_lower.contains("mistral") {
        if tmpl_lower.contains("v7") {
            LlmChatTemplate::MistralV7
        } else if tmpl_lower.contains("v3") {
            LlmChatTemplate::MistralV3
        } else {
            LlmChatTemplate::MistralV1
        }
    } else if tmpl_lower.contains("phi") {
        if tmpl_lower.contains("4") {
            LlmChatTemplate::Phi4
        } else {
            LlmChatTemplate::Phi3
        }
    } else if tmpl_lower.contains("deepseek") {
        if tmpl_lower.contains("3") {
            LlmChatTemplate::DeepSeek3
        } else if tmpl_lower.contains("2") {
            LlmChatTemplate::DeepSeek2
        } else if tmpl_lower.contains("ocr") {
            LlmChatTemplate::DeepSeekOcr
        } else {
            LlmChatTemplate::DeepSeek
        }
    } else if tmpl_lower.contains("gemma") {
        LlmChatTemplate::Gemma
    } else if tmpl_lower.contains("vicuna") {
        LlmChatTemplate::Vicuna
    } else if tmpl_lower.contains("zephyr") {
        LlmChatTemplate::Zephyr
    } else {
        LlmChatTemplate::Unknown
    }
}

pub fn llm_chat_apply_template(
    tmpl: LlmChatTemplate,
    chat: &[LlamaChatMessage],
    add_ass: bool,
) -> String {
    match tmpl {
        LlmChatTemplate::ChatML => apply_chatml(chat, add_ass),
        LlmChatTemplate::Llama2 => apply_llama2(chat, add_ass),
        LlmChatTemplate::Llama3 => apply_llama3(chat, add_ass),
        _ => format!("Unsupported template: {:?}", tmpl),
    }
}

fn apply_chatml(chat: &[LlamaChatMessage], add_ass: bool) -> String {
    let mut result = String::new();
    result.push_str("<|im_start|>system\nYou are a helpful assistant.<|im_end|>\n");

    for msg in chat {
        result.push_str(&format!("<|im_start|>{}<|im_end|>\n", msg.role));
        result.push_str(&format!("{}<|im_end|>\n", msg.content));
    }

    if add_ass {
        result.push_str("<|im_start|>assistant\n");
    }

    result
}

fn apply_llama2(chat: &[LlamaChatMessage], add_ass: bool) -> String {
    let mut result = String::new();

    for (i, msg) in chat.iter().enumerate() {
        if i == 0 && msg.role == "system" {
            result.push_str(&format!("[INST] <<SYS>>\n{}\n<</SYS>>\n\n", msg.content));
        } else if msg.role == "user" {
            result.push_str(&format!("[INST] {} [/INST] ", msg.content));
        } else if msg.role == "assistant" {
            result.push_str(&format!("{} ", msg.content));
        }
    }

    if add_ass {
        // Response continues
    }

    result
}

fn apply_llama3(chat: &[LlamaChatMessage], add_ass: bool) -> String {
    let mut result = String::new();

    for msg in chat {
        result.push_str(&format!("<|start_header_id|>{}<|end_header_id|>\n\n{}<|eot_id|>\n", msg.role, msg.content));
    }

    if add_ass {
        result.push_str("<|start_header_id|>assistant<|end_header_id|>\n\n");
    }

    result
}