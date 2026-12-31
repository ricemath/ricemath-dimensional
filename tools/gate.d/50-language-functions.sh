step "Language functions against the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
case "$(uname -s)" in
    Darwin) CAPI_SO=target/release/libricemath_dimensional_capi.dylib ;;
    *) CAPI_SO=target/release/libricemath_dimensional_capi.so ;;
esac
if [ -f "$CAPI_SO" ]; then python3 -I tools/check_language_functions.py --exports "$CAPI_SO"; else echo "exports: no $CAPI_SO, SKIPPED"; fi
