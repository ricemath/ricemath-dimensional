step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

step "C number forms: generated adapters and index coverage"
python3 -I tools/gen_capi_number_forms.py --check
cargo test --offline --locked $J -p ricemath-dimensional-capi --test number_forms --test generated_number_forms
