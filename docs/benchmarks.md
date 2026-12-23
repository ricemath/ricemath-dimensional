# Plain call benchmarks

Representative common calls: Reynolds, Mach and Prandtl. These are selected
for flow, compressibility and heat transfer; no usage telemetry is available.

Method: cargo bench --offline --locked -j 2 --bench plain_calls, release profile,
10,000 warmup calls, then seven samples of 200,000 calls per function and type.
The table reports the median elapsed nanoseconds per call, including loop and
black_box overhead. Inputs and the Result are passed through black_box.
Inputs are coherent test numbers, all positive and away from domain edges.
These measurements are descriptive; there is no timing pass/fail threshold.

Baseline: Rust package 0.1.2, before uncertainty support.
Reproduce with the command above; stdout is the complete generated report.

| Function and type | Median ns/call |
|---|---:|
| reynolds (1.25_f64, 2.5, 0.75, 0.125) | 49.58 |
| mach (1.25_f64, 2.5) | 29.92 |
| prandtl (1.25_f64, 2.5, 0.75) | 39.53 |
| reynolds (1.25_f32, 2.5, 0.75, 0.125) | 39.96 |
| mach (1.25_f32, 2.5) | 29.46 |
| prandtl (1.25_f32, 2.5, 0.75) | 31.32 |
