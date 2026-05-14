/// GPU / driver detection and backend recommendation.
///
/// Reads only stable OS interfaces (procfs, sysfs, ldconfig) — no NVML, no CUDA calls.
/// Safe to call even when drivers are broken or no GPU is present.
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct GpuReport {
    pub nvidia: Option<NvidiaInfo>,
    pub recommendation: Recommendation,
}

#[derive(Debug, Clone)]
pub struct NvidiaInfo {
    pub gpu_name: String,
    /// Version string from the kernel module (e.g. "535.288.01")
    pub kernel_driver: String,
    /// Version found in the userspace libcuda.so symlink (e.g. "580.142")
    pub libcuda_version: Option<String>,
    pub cuda_toolkit: Option<String>,
    pub driver_ok: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Recommendation {
    /// CUDA fully usable — compiled with the feature and driver is healthy
    UseCuda,
    /// GPU present and driver is healthy, but binary lacks --features cuda
    RecompileWithCuda,
    /// GPU present but kernel/userspace driver versions don't match
    FixDriver { kernel: String, userspace: String },
    /// No GPU found or driver not installed
    CpuOnly,
}

pub fn detect() -> GpuReport {
    let nvidia = detect_nvidia();
    let recommendation = recommend(&nvidia);
    GpuReport { nvidia, recommendation }
}

/// Print a human-readable summary to stderr.
pub fn print_report(report: &GpuReport) {
    match &report.nvidia {
        Some(info) => {
            eprintln!("GPU: {} (driver {})", info.gpu_name, info.kernel_driver);
            if let Some(tk) = &info.cuda_toolkit {
                eprintln!("CUDA toolkit: {}", tk);
            }
        }
        None => {
            eprintln!("GPU: none detected");
        }
    }

    match &report.recommendation {
        Recommendation::UseCuda => {
            eprintln!("Backend: CUDA (GPU acceleration active)");
        }
        Recommendation::RecompileWithCuda => {
            eprintln!(
                "Backend: CPU  ⚠  GPU detected but CUDA support not compiled in.\n\
                 For GPU acceleration, recompile with:\n\
                 \n\
                 \tcargo build --release --features cuda\n"
            );
        }
        Recommendation::FixDriver { kernel, userspace } => {
            eprintln!(
                "Backend: CPU  ⚠  Driver version mismatch.\n\
                 \n\
                 \tKernel module : {kernel}\n\
                 \tUserspace libs: {userspace}\n\
                 \n\
                 Both must match. To fix, run one of:\n\
                 \n\
                 \t# Option A — upgrade kernel module to {userspace}:\n\
                 \tsudo apt install nvidia-driver-{major_u}\n\
                 \tsudo reboot\n\
                 \n\
                 \t# Option B — downgrade userspace to {kernel}:\n\
                 \tsudo apt install nvidia-driver-{major_k}\n\
                 \tsudo reboot\n",
                kernel = kernel,
                userspace = userspace,
                major_u = major(userspace),
                major_k = major(kernel),
            );
        }
        Recommendation::CpuOnly => {
            eprintln!("Backend: CPU (no GPU detected)");
        }
    }
}

// ── internals ────────────────────────────────────────────────────────────────

fn detect_nvidia() -> Option<NvidiaInfo> {
    // Kernel module version lives in procfs — always reliable
    let kernel_driver = read_kernel_driver_version()?;

    let gpu_name = read_gpu_name().unwrap_or_else(|| "NVIDIA GPU".to_string());
    let libcuda_version = find_libcuda_version();
    let cuda_toolkit = read_nvcc_version();

    let driver_ok = match &libcuda_version {
        Some(lib) => versions_match(&kernel_driver, lib),
        None => false,
    };

    Some(NvidiaInfo {
        gpu_name,
        kernel_driver,
        libcuda_version,
        cuda_toolkit,
        driver_ok,
    })
}

fn recommend(nvidia: &Option<NvidiaInfo>) -> Recommendation {
    let Some(info) = nvidia else {
        return Recommendation::CpuOnly;
    };

    if !info.driver_ok {
        let userspace = info
            .libcuda_version
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        return Recommendation::FixDriver {
            kernel: info.kernel_driver.clone(),
            userspace,
        };
    }

    if cfg!(feature = "cuda") {
        Recommendation::UseCuda
    } else {
        Recommendation::RecompileWithCuda
    }
}

/// Read kernel driver version from `/proc/driver/nvidia/version`.
fn read_kernel_driver_version() -> Option<String> {
    let text = std::fs::read_to_string("/proc/driver/nvidia/version").ok()?;
    // "NVRM version: NVIDIA UNIX x86_64 Kernel Module  535.288.01  ..."
    let version = text
        .split_whitespace()
        .find(|tok| tok.contains('.') && tok.chars().next().map_or(false, |c| c.is_ascii_digit()))?;
    Some(version.to_string())
}

/// Get GPU name from sysfs PCI device name via lspci (best-effort).
fn read_gpu_name() -> Option<String> {
    let output = Command::new("lspci").output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .find(|l| l.to_lowercase().contains("nvidia") && l.to_lowercase().contains("vga"))?;
    // Strip the PCI address prefix
    let after_bracket = line.find('[').and_then(|i| line[i..].find(']').map(|j| &line[i + 1..i + j]));
    after_bracket.map(|s| s.to_string())
}

/// Find the libcuda.so userspace version by inspecting the versioned symlink.
fn find_libcuda_version() -> Option<String> {
    // Standard Debian/Ubuntu path
    let candidates = [
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib64",
        "/usr/local/cuda/lib64",
    ];

    for dir in &candidates {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let s = name.to_string_lossy();
                // Match "libcuda.so.580.142" but not plain "libcuda.so" or "libcuda.so.1"
                if s.starts_with("libcuda.so.") {
                    let ver = &s["libcuda.so.".len()..];
                    if ver.contains('.') {
                        return Some(ver.to_string());
                    }
                }
            }
        }
    }

    // Fallback: ask ldconfig
    let out = Command::new("ldconfig").args(["-p"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.contains("libcuda.so.") && !line.contains("libcuda.so.1 ") {
            if let Some(ver_start) = line.find("libcuda.so.") {
                let ver = &line[ver_start + "libcuda.so.".len()..];
                let ver = ver.split_whitespace().next().unwrap_or("");
                if ver.contains('.') {
                    return Some(ver.to_string());
                }
            }
        }
    }
    None
}

/// Get CUDA toolkit version from nvcc.
fn read_nvcc_version() -> Option<String> {
    let nvcc_paths = ["/usr/local/cuda/bin/nvcc", "nvcc"];
    for nvcc in &nvcc_paths {
        if let Ok(out) = Command::new(nvcc).arg("--version").output() {
            let text = String::from_utf8_lossy(&out.stdout);
            // "release 11.8, V11.8.89"
            if let Some(pos) = text.find("release ") {
                let rest = &text[pos + "release ".len()..];
                let ver = rest.split(',').next().unwrap_or("").trim();
                if !ver.is_empty() {
                    return Some(ver.to_string());
                }
            }
        }
        // Only try the bare name if the absolute path didn't work
        if Path::new(nvcc).is_absolute() || *nvcc == "nvcc" {
            break;
        }
    }
    None
}

/// True when kernel and userspace versions share the same major.minor prefix.
/// Accepts "535.288.01" vs "535.288" as matching.
fn versions_match(kernel: &str, libcuda: &str) -> bool {
    fn major_minor(v: &str) -> &str {
        let dot2 = v.match_indices('.').nth(1).map(|(i, _)| i).unwrap_or(v.len());
        &v[..dot2]
    }
    major_minor(kernel) == major_minor(libcuda)
}

fn major(v: &str) -> &str {
    v.split('.').next().unwrap_or(v)
}
