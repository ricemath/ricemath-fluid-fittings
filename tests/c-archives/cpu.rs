//! Says if this processor has an x86-64 level. Use: `cpu x86-64-v3` or `cpu x86-64-v4`.
//! Exit 0 when the level is present, 1 when it is not, 2 for a bad argument.

#[cfg(target_arch = "x86_64")]
fn has_v3() -> bool {
    use std::arch::is_x86_feature_detected as d;
    d!("avx")
        && d!("avx2")
        && d!("bmi1")
        && d!("bmi2")
        && d!("f16c")
        && d!("fma")
        && d!("lzcnt")
        && d!("movbe")
}

#[cfg(target_arch = "x86_64")]
fn has_v4() -> bool {
    use std::arch::is_x86_feature_detected as d;
    has_v3() && d!("avx512f") && d!("avx512bw") && d!("avx512cd") && d!("avx512dq") && d!("avx512vl")
}

#[cfg(not(target_arch = "x86_64"))]
fn has_v3() -> bool {
    false
}

#[cfg(not(target_arch = "x86_64"))]
fn has_v4() -> bool {
    false
}

fn main() {
    let code = match std::env::args().nth(1).as_deref() {
        Some("x86-64-v3") => i32::from(!has_v3()),
        Some("x86-64-v4") => i32::from(!has_v4()),
        _ => 2,
    };
    std::process::exit(code);
}
