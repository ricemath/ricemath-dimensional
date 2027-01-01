/* Given exact XLL exports, compare the C results and reject malformed cells. */
static void exact_echelon(HMODULE dll, const double *values, size_t count) {
    LOAD(One, fn, "xll_echelon_form");
    XLOPER12 input_cells[112]; XLOPER12 input = vector(input_cells, values, count);
    rm_dimensional_dimension vars[16] = {0}; rm_dimensional_echelon expected = {0};
    for (size_t i = 0; i < count; ++i) { vars[i/7].exponents[i%7] = (int32_t)values[i]; }
    check(rm_dimensional_echelon_form(vars, count/7, &expected, NULL) == 0);
    const XLOPER12 *actual = fn(&input);
    double out[233] = {0}; out[0] = (double)expected.rank; out[1] = (double)expected.variables;
    for (size_t i = 0; i < 7; ++i) { out[2+i] = (double)expected.pivots[i]; }
    size_t n = 9;
    for (size_t row = 0; row < 7; ++row) {
        for (size_t col = 0; col < count/7; ++col) {
            out[n++] = (double)expected.entries[row][col].num;
            out[n++] = (double)expected.entries[row][col].den;
        }
    }
    check(compare(actual, out, n, 0));
}
static void invalid_rational(One fn, const double *values, size_t n) {
    XLOPER12 storage[2]; XLOPER12 input = vector(storage, values, n); error(fn(&input));
}
static void invalid_dimension(Pair fn, const double *values) {
    XLOPER12 storage[7]; XLOPER12 input = vector(storage, values, 7); error(fn(&input, &input));
}
static void invalid_power(Format fn, double first, double exponent) {
    const double values[7] = {first, 0, 0, 0, 0, 0, 0};
    XLOPER12 storage[7]; XLOPER12 input = vector(storage, values, 7); error(fn(&input, exponent));
}
static void exact_edges(HMODULE dll) {
    LOAD(Zero, version, "xll_version"); check(same(version(), rm_dimensional_version()));
    LOAD(Two, make, "xll_rational_new"); LOAD(One, neg, "xll_rational_checked_neg");
    LOAD(Pair, add, "xll_rational_checked_add"); LOAD(Pair, div, "xll_rational_checked_div");
    LOAD(Pair, mul, "xll_rational_checked_mul");
    const double values[] = {2, 3}; const double zero[] = {0, 1};
    XLOPER12 ac[2]; XLOPER12 zc[2]; XLOPER12 a = vector(ac, values, 2); XLOPER12 z = vector(zc, zero, 2);
    error(make(1, 0)); error(make(0.5, 1)); error(make(DBL_MAX, 1));
    error(neg(NULL)); error(add(&a, NULL)); error(div(&a, &z));
    const double bad_den[] = {2, 0}; const double large[] = {9007199254740992.0, 1};
    invalid_rational(neg, bad_den, 2); invalid_rational(neg, values, 1); invalid_rational(neg, large, 2);
    XLOPER12 text = {.xltype = xltypeStr}; XLOPER12 text_input = {.xltype = xltypeMulti};
    text_input.val.array.lparray = &text; text_input.val.array.rows = 1; text_input.val.array.columns = 1; error(neg(&text_input));
    const double max[] = {9007199254740991.0, 1}; XLOPER12 mc[2]; XLOPER12 m = vector(mc, max, 2);
    error(add(&m, &m)); error(mul(&m, &m));
    LOAD(Pair, product, "xll_dimension_product"); LOAD(Pair, quotient, "xll_dimension_quotient");
    LOAD(Format, power, "xll_dimension_power"); LOAD(One, form, "xll_echelon_form");
    double dims[112] = {0}; XLOPER12 dc[112]; XLOPER12 d = vector(dc, dims, 7);
    error(product(&d, NULL)); error(quotient(NULL, &d)); error(power(&d, 0.5)); error(power(&d, 2147483648.0));
    const double max_dimension[7] = {INT32_MAX, 0, 0, 0, 0, 0, 0};
    const double fractional_dimension[7] = {0.5, 0, 0, 0, 0, 0, 0};
    invalid_power(power, INT32_MAX, 2); invalid_dimension(product, max_dimension);
    invalid_power(power, INT32_MIN, -1); invalid_dimension(product, fractional_dimension);
    XLOPER12 short_input = vector(dc, dims, 6); error(power(&short_input, 1));
    const double large_dimension[7] = {17, 0, 0, 0, 0, 0, 0};
    XLOPER12 large_input = vector(dc, large_dimension, 7); error(form(NULL)); error(form(&large_input));
    dims[1] = 2; dims[8] = 1; exact_echelon(dll, dims, 14);
    exact_echelon(dll, dims, 112);
}
