step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

step "C number forms: generated adapters and index coverage"
python3 -I tools/gen_capi_number_forms.py --check
cargo test --offline --locked $J -p ricemath-dimensional-capi --test number_forms --test generated_number_forms
cargo build --offline --locked $J --release -p ricemath-dimensional-capi
mkdir -p target/capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/number_forms.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm -o target/capi/number-forms
target/capi/number-forms

step "Python number forms: generated table and stubs"
python3 -I tools/gen_python_forms.py --check

step "JavaScript number forms: generated adapters and index coverage"
python3 -I tools/gen_wasm_number_forms.py --check
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-dimensional-wasm
node --test wasm/tests/number_forms.mjs
