//! Says whether this processor has an x86-64 level. Exit 0: it has the level.
//! Exit 3: it has v3 but not v4. Exit 2: it lacks v3 or the name is unknown.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx")
        && has!("avx2")
        && has!("bmi1")
        && has!("bmi2")
        && has!("f16c")
        && has!("fma")
        && has!("lzcnt")
        && has!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has_v3()
        && has!("avx512f")
        && has!("avx512bw")
        && has!("avx512cd")
        && has!("avx512dq")
        && has!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let code = match level.as_str() {
        "x86-64-v3" if has_v3() => 0,
        "x86-64-v4" if has_v4() => 0,
        "x86-64-v4" if has_v3() => 3,
        _ => 2,
    };
    std::process::exit(code);
}
