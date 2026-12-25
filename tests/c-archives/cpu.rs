//! Says if this processor has an x86-64 level: `cpu <x86-64-v3|x86-64-v4>`.
//! Exit 0: the processor has the level. Exit 3: it has not. Exit 2: bad use.
use std::process::ExitCode;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has(feature: &str) -> bool {
    use std::arch::is_x86_feature_detected as d;
    match feature {
        "avx" => d!("avx"),
        "avx2" => d!("avx2"),
        "bmi1" => d!("bmi1"),
        "bmi2" => d!("bmi2"),
        "f16c" => d!("f16c"),
        "fma" => d!("fma"),
        "lzcnt" => d!("lzcnt"),
        "movbe" => d!("movbe"),
        "avx512f" => d!("avx512f"),
        "avx512bw" => d!("avx512bw"),
        "avx512cd" => d!("avx512cd"),
        "avx512dq" => d!("avx512dq"),
        "avx512vl" => d!("avx512vl"),
        _ => false,
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has(_feature: &str) -> bool {
    false
}

const V3: [&str; 8] = ["avx", "avx2", "bmi1", "bmi2", "f16c", "fma", "lzcnt", "movbe"];
const V4: [&str; 5] = ["avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"];

fn main() -> ExitCode {
    let level = std::env::args().nth(1).unwrap_or_default();
    let mut needed: Vec<&str> = V3.to_vec();
    match level.as_str() {
        "x86-64-v3" => {}
        "x86-64-v4" => needed.extend(V4),
        _ => {
            eprintln!("usage: cpu x86-64-v3|x86-64-v4");
            return ExitCode::from(2);
        }
    }
    let missing: Vec<&str> = needed.into_iter().filter(|f| !has(f)).collect();
    if missing.is_empty() {
        ExitCode::SUCCESS
    } else {
        eprintln!("{level}: missing {}", missing.join(" "));
        ExitCode::from(3)
    }
}
