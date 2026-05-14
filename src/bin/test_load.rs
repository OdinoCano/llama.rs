use llama_cpp::inference::Model;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let model_path = Path::new("/home/cade/models/phi3-mini.gguf");
    eprintln!("Loading model...");
    let model = Model::load(model_path, None)?;
    eprintln!("Model format: {:?}", model.format());
    eprintln!("Model loaded successfully!");
    Ok(())
}
