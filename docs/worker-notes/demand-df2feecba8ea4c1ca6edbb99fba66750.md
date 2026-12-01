I will implement the forces and mass module rows within the six named source, test, and spec paths.
I will first write and run replay and property tests to demonstrate the missing functions.
I will follow the module contracts and use the existing scaled ratio helper.
I will run the focused Rust tests and the declared gate, recording any failures here.
This worker note is the additional path explicitly required by the session instructions.
Read the contracts and specs; wrote replay counts and f32/f64 property tests. The first run failed on missing imports and test casts; removed the casts and reran before implementation.
Implemented all nine functions with signature-order checks and the specified ratio factors; all 13 focused tests pass, including exact scaling, signs, zero factors, and the Schmidt/Lewis identity for both types. Next: full gate and scope review.
Finished: tools/gate.sh exited 0 with GATE GREEN; default and no_std tests, doctests, clippy, docs, fixture checks, and the microcontroller build passed. Only the six task paths and this required worker note were edited.
