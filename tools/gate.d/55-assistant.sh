step "Assistant descriptions: an entry for each function, true examples, word search"
PYTHONPATH=python RICEMATH_DIMENSIONAL_LIB="$PWD/target/release/libricemath_dimensional_capi.so" python3 tools/check_assistant.py pyrmathdimensional --self-test
PYTHONPATH=python RICEMATH_DIMENSIONAL_LIB="$PWD/target/release/libricemath_dimensional_capi.so" python3 tools/check_assistant.py pyrmathdimensional
