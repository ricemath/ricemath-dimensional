# Plain call benchmarks

Source revision: 14b627f487785f97dc5b05456dcd61d768692fe5 (library sources unchanged).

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
| reynolds (1.25_f64, 2.5, 0.75, 0.125) | 57.87 |
| mach (1.25_f64, 2.5) | 38.36 |
| prandtl (1.25_f64, 2.5, 0.75) | 49.67 |
| reynolds (1.25_f32, 2.5, 0.75, 0.125) | 43.62 |
| mach (1.25_f32, 2.5) | 27.70 |
| prandtl (1.25_f32, 2.5, 0.75) | 35.99 |
