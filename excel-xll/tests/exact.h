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
static void exact_edges(HMODULE dll) {
    LOAD(Zero, version, "xll_version"); check(same(version(), rm_dimensional_version()));
    LOAD(Two, make, "xll_rational_new"); LOAD(One, neg, "xll_rational_checked_neg");
    LOAD(Pair, add, "xll_rational_checked_add"); LOAD(Pair, div, "xll_rational_checked_div");
    LOAD(Pair, mul, "xll_rational_checked_mul");
    double values[] = {2, 3}; double zero[] = {0, 1};
    XLOPER12 ac[2]; XLOPER12 zc[2]; XLOPER12 a = vector(ac, values, 2); XLOPER12 z = vector(zc, zero, 2);
    error(make(1, 0)); error(make(0.5, 1)); error(make(DBL_MAX, 1));
    error(neg(NULL)); error(add(&a, NULL)); error(div(&a, &z));
    ac[1].val.num = 0; error(neg(&a)); ac[1].val.num = 3;
    a.val.array.columns = 1; error(neg(&a)); a.val.array.columns = 2;
    ac[0].xltype = xltypeStr; error(neg(&a)); ac[0].xltype = xltypeNum;
    ac[0].val.num = 9007199254740991.0; ac[1].val.num = 1;
    error(add(&a, &a)); error(mul(&a, &a));
    ac[0].val.num = 9007199254740992.0; error(neg(&a));
    LOAD(Pair, product, "xll_dimension_product"); LOAD(Pair, quotient, "xll_dimension_quotient");
    LOAD(Format, power, "xll_dimension_power"); LOAD(One, form, "xll_echelon_form");
    double dims[112] = {0}; XLOPER12 dc[112]; XLOPER12 d = vector(dc, dims, 7);
    error(product(&d, NULL)); error(quotient(NULL, &d)); error(power(&d, 0.5)); error(power(&d, 2147483648.0));
    dc[0].val.num = INT32_MAX; error(power(&d, 2)); error(product(&d, &d));
    dc[0].val.num = INT32_MIN; dc[1].val.num = 0; error(power(&d, -1));
    dc[0].val.num = 0.5; error(product(&d, &d)); dc[0].val.num = 0;
    d.val.array.columns = 6; error(power(&d, 1)); d.val.array.columns = 7;
    error(form(NULL)); dc[0].val.num = 17; error(form(&d));
    dims[1] = 2; dims[8] = 1; exact_echelon(dll, dims, 14);
    exact_echelon(dll, dims, 112);
}
