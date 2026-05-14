pub fn llama_build_number() -> i32 {
    0
}

pub fn llama_commit() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn llama_compiler() -> &'static str {
    "rustc"
}

pub fn llama_build_target() -> &'static str {
    "unknown"
}

pub fn llama_build_info() -> String {
    format!("{}", env!("CARGO_PKG_VERSION"))
}

pub fn llama_print_build_info() {
    println!("Build: {}", llama_build_info());
    println!("Commit: {}", llama_commit());
    println!("Compiler: {}", llama_compiler());
}