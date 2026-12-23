//! Dependency-free timing: `cargo bench --offline --locked -j 2 --bench plain_calls`.
//! To refresh the report, redirect stdout to docs/benchmarks.md after a successful run.

use core::hint::black_box;
use std::io::{self, Write};
use std::process::Command;
use std::time::Instant;

fn measure(name: &str, mut call: impl FnMut(), out: &mut impl Write) -> io::Result<()> {
    const CALLS: u32 = 200_000;
    for _ in 0..10_000 {
        call();
    }
    let mut samples = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..CALLS {
            call();
        }
        samples.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    samples.sort_by(f64::total_cmp);
    let median = samples
        .get(3)
        .copied()
        .ok_or_else(|| io::Error::other("missing sample"))?;
    let minimum = samples
        .first()
        .copied()
        .ok_or_else(|| io::Error::other("missing sample"))?;
    let maximum = samples
        .last()
        .copied()
        .ok_or_else(|| io::Error::other("missing sample"))?;
    writeln!(
        out,
        "| {name} | {median:.2} | {minimum:.2} | {maximum:.2} |"
    )
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let head = Command::new("git").args(["rev-parse", "HEAD"]).output()?;
    if !head.status.success() {
        return Err(io::Error::other("cannot identify benchmark revision"));
    }
    writeln!(out, "# Plain call benchmarks\n")?;
    writeln!(
        out,
        "Source revision: {} (library sources unchanged).\n",
        String::from_utf8_lossy(&head.stdout).trim()
    )?;
    writeln!(
        out,
        "Representative common calls: Reynolds, Mach and Prandtl. These are selected"
    )?;
    writeln!(
        out,
        "for flow, compressibility and heat transfer; no usage telemetry is available.\n"
    )?;
    writeln!(
        out,
        "Method: cargo bench --offline --locked -j 2 --bench plain_calls, release profile,"
    )?;
    writeln!(
        out,
        "10,000 warmup calls, then seven samples of 200,000 calls per function and type."
    )?;
    writeln!(
        out,
        "The table reports median, minimum and maximum nanoseconds per call, including loop and"
    )?;
    writeln!(
        out,
        "black_box overhead. Inputs and the Result are passed through black_box."
    )?;
    writeln!(
        out,
        "Inputs are coherent test numbers, all positive and away from domain edges."
    )?;
    writeln!(
        out,
        "These measurements are descriptive; there is no timing pass/fail threshold.\n"
    )?;
    writeln!(
        out,
        "Rust package {}; plain implementations are unchanged by optional uncertainty support.",
        env!("CARGO_PKG_VERSION")
    )?;
    writeln!(
        out,
        "Reproduce with the command above; stdout is the complete generated report.\n"
    )?;
    writeln!(
        out,
        "| Function and type | Median ns/call | Minimum | Maximum |\n|---|---:|---:|---:|"
    )?;
    macro_rules! time {
        ($name:ident, $($value:expr),+) => {
            measure(stringify!($name($($value),+)), || {
                black_box(ricemath_dimensional::$name($(black_box($value)),+)).ok();
            }, &mut out)?;
        };
    }
    time!(reynolds, 1.25_f64, 2.5, 0.75, 0.125);
    time!(mach, 1.25_f64, 2.5);
    time!(prandtl, 1.25_f64, 2.5, 0.75);
    time!(reynolds, 1.25_f32, 2.5, 0.75, 0.125);
    time!(mach, 1.25_f32, 2.5);
    time!(prandtl, 1.25_f32, 2.5, 0.75);
    Ok(())
}
