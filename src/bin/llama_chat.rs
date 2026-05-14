/// Interactive multi-turn chat CLI.
///
/// Usage:
///   ./llama-chat --model /path/to/model.gguf [--system "You are..."] [--temp 0.7]
use anyhow::Result;
use llama_cpp::inference::{GenerateParams, Model};
use llama_cpp::gpu_info;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> Result<()> {
    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("warn,mistralrs_core=warn")),
        )
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = std::env::args().collect();

    let mut model_path: Option<PathBuf> = None;
    let mut tok_model_id: Option<String> = None;
    let mut params = GenerateParams { n_predict: 1024, ..GenerateParams::default() };
    let mut system_prompt: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--model" | "-m"     => { i += 1; model_path = Some(PathBuf::from(&args[i])); }
            "--tok-model-id"     => { i += 1; tok_model_id = Some(args[i].clone()); }
            "--system" | "-s"    => { i += 1; system_prompt = Some(args[i].clone()); }
            "--temp"             => { i += 1; params.temperature = args[i].parse()?; }
            "--top-p"            => { i += 1; params.top_p = args[i].parse()?; }
            "--top-k"            => { i += 1; params.top_k = args[i].parse()?; }
            "--repeat-penalty"   => { i += 1; params.repetition_penalty = args[i].parse()?; }
            "--n-predict" | "-n" => { i += 1; params.n_predict = args[i].parse()?; }
            _ => {}
        }
        i += 1;
    }

    let model_path = model_path.ok_or_else(|| anyhow::anyhow!("--model is required"))?;

    gpu_info::print_report(&gpu_info::detect());
    eprintln!();
    eprintln!("Loading: {}", model_path.display());
    let model = Model::load(&model_path, tok_model_id.as_deref())?;
    eprintln!("Ready. Type your message and press Enter. Use /exit or Ctrl+D to quit.\n");

    let mut history: Vec<(String, String)> = Vec::new();

    if let Some(sys) = system_prompt {
        history.push(("system".to_string(), sys));
    }

    let stdin = io::stdin();
    loop {
        eprint!("You: ");
        io::stderr().flush()?;

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF / Ctrl+D
            Ok(_) => {}
            Err(e) => return Err(e.into()),
        }

        let user_msg = line.trim().to_string();
        if user_msg.is_empty() {
            continue;
        }
        if user_msg == "/exit" || user_msg == "/quit" {
            break;
        }
        if user_msg == "/clear" {
            history.retain(|(role, _)| role == "system");
            eprintln!("[conversation cleared]");
            continue;
        }

        history.push(("user".to_string(), user_msg));

        eprint!("Assistant: ");
        io::stderr().flush()?;

        let reply = model
            .chat_stream(&history, &params, |tok| {
                print!("{tok}");
                let _ = io::stdout().flush();
            })
            .await?;

        println!();
        history.push(("assistant".to_string(), reply));
    }

    eprintln!("\nBye.");
    Ok(())
}
