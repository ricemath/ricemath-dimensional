# Plain call benchmarks

Source revision: 16b0a1f9fb073f82537c21e9c67933645b22727e (library sources unchanged).

Representative common calls: Reynolds, Mach and Prandtl. These are selected
for flow, compressibility and heat transfer; no usage telemetry is available.

Method: cargo bench --offline --locked -j 2 --bench plain_calls, release profile,
10,000 warmup calls, then seven samples of 200,000 calls per function and type.
The table reports median, minimum and maximum nanoseconds per call, including loop and
black_box overhead. Inputs and the Result are passed through black_box.
Inputs are coherent test numbers, all positive and away from domain edges.
These measurements are descriptive; there is no timing pass/fail threshold.

Rust package 0.1.2; plain implementations are unchanged by optional uncertainty support.
Reproduce with the command above; stdout is the complete generated report.

| Function and type | Median ns/call | Minimum | Maximum |
|---|---:|---:|---:|
| reynolds (1.25_f64, 2.5, 0.75, 0.125) | 36.75 | 35.09 | 47.63 |
| mach (1.25_f64, 2.5) | 19.58 | 19.29 | 24.75 |
| prandtl (1.25_f64, 2.5, 0.75) | 31.45 | 26.71 | 43.73 |
| reynolds (1.25_f32, 2.5, 0.75, 0.125) | 31.05 | 30.40 | 49.69 |
| mach (1.25_f32, 2.5) | 16.98 | 16.61 | 18.59 |
| prandtl (1.25_f32, 2.5, 0.75) | 23.70 | 23.33 | 24.62 |
