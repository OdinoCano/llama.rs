# llama.rs

Rust LLM inference library and CLI built on top of [mistral.rs](https://github.com/EricLBuehler/mistral.rs) and [candle](https://github.com/huggingface/candle). Supports CPU and NVIDIA CUDA acceleration, including Pascal-generation GPUs (sm_61+).

## Features

- Run GGUF and GGML quantized models locally
- CUDA GPU acceleration (NVIDIA, sm_61+)
- Streaming and batch generation
- Automatic dtype selection (F16 on Pascal, BF16 on Ampere+)
- GPU driver health detection at startup
- Sampling controls: temperature, top-p, top-k, repetition penalty

## Requirements

- Rust 1.75+
- **CPU build:** no extra dependencies
- **CUDA build:**
  - CUDA Toolkit 12.x (CUDA 12.6 recommended)
  - GCC 11 as NVCC host compiler (`gcc-11`)
  - NVIDIA driver 520+

## Building

### CPU only

```bash
cargo build --release --bin llama-run
```

### CUDA (GPU acceleration)

```bash
PATH="/usr/local/cuda-12.6/bin:$PATH" \
NVCC_CCBIN=/usr/bin/gcc-11 \
cargo build --release --features cuda --bin llama-run
```

The build automatically detects GPU compute capability and applies the correct code paths:

| Architecture | Compute cap | Notes |
|---|---|---|
| Pascal (P4000, 1080, etc.) | sm_61 | F16 only, no Tensor Cores |
| Volta / Turing | sm_70–sm_75 | Tensor Core WMMA enabled |
| Ampere+ | sm_80+ | BF16 + Tensor Cores |

## Usage

```
./target/release/llama-run [OPTIONS]

Options:
  -m, --model <path>         Path to model file (required)
  -p, --prompt <text>        Input prompt (default: "Hello!")
      --system <text>        System prompt
  -n, --n-predict <n>        Max tokens to generate (default: 512)
      --temp <f>             Temperature (default: 0.7)
      --top-p <f>            Top-p sampling (default: 0.9)
      --top-k <n>            Top-k sampling (default: 40)
      --repeat-penalty <f>   Repetition penalty (default: 1.1)
      --tok-model-id <id>    HuggingFace tokenizer model ID (optional)
      --stream               Stream output token by token
```

### Examples

```bash
# Basic generation
./target/release/llama-run \
  --model /path/to/model.gguf \
  --prompt "What is the capital of France?"

# Streaming output with a system prompt
./target/release/llama-run \
  --model /path/to/model.gguf \
  --system "You are a helpful assistant." \
  --prompt "Explain recursion in simple terms." \
  --n-predict 256 \
  --stream

# Code generation
./target/release/llama-run \
  --model /path/to/Qwen2.5-Coder-7B-Instruct-Q4_K_M.gguf \
  --prompt "Write a binary search in Rust." \
  --temp 0.2 \
  --n-predict 512 \
  --stream
```

## Supported model formats

| Extension | Format |
|---|---|
| `.gguf` | GGUF (recommended) |
| `.ggml` | GGML (legacy) |
| `.safetensors` | Safetensors |
| `.bin`, `.pt` | PyTorch |
| `.gptq` | GPTQ |
| `.awq` | AWQ |
| `.ckpt` | Checkpoint |

## Library API

```rust
use llama_cpp::inference::{GenerateParams, Model};

let model = Model::load(Path::new("model.gguf"), None)?;

// Batch generation
let output = model.generate("Hello!", &GenerateParams::default()).await?;

// Streaming generation
model.stream("Hello!", &GenerateParams::default(), |token| {
    print!("{token}");
}).await?;
```

## Project structure

```
src/
  bin/llama_run.rs   — CLI entry point
  inference.rs       — Model loading and generation API
  gpu_info.rs        — GPU / driver detection
  lib.rs             — Public module re-exports
  ...                — Supporting modules (tokenizer, sampler, chat templates, etc.)
patches/
  candle-kernels-0.10.2/     — candle CUDA kernels (Pascal-compatible)
  mistralrs-core-0.8.1/      — mistral.rs core (Pascal-compatible)
  mistralrs-quant-0.8.1/     — mistral.rs quantization (Pascal-compatible)
```

## Pascal GPU compatibility patches

Upstream `mistralrs-core` and `candle-kernels` target Ampere (sm_80+) and Volta (sm_70+). The `patches/` directory contains local overrides that make the stack compile and run on Pascal (sm_61):

- `atomicAdd(__half*)` emulated via 32-bit CAS
- WMMA / Tensor Core kernels replaced with no-op stubs
- BF16 dequantization uses float intermediaries on sm_61

## License

MIT — see [LICENSE](LICENSE).

Incorporates code from:
- [ggml](https://github.com/ggerganov/ggml) — Copyright (c) 2023-2026 The ggml authors
- [mistral.rs](https://github.com/EricLBuehler/mistral.rs) — Copyright (c) 2024 Eric Buehler
# llama.rs
