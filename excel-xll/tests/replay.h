/* Included by harness.c so the declared gate links the replay. */
static int replay(HMODULE dll, const char *path);
static int coverage(HMODULE dll) {
    static const char *const required[] = {
        "richardson", "eckert", "reynolds", "reynolds_kinematic", "mach", "froude", "euler",
        "strouhal", "knudsen", "weber", "capillary", "bond", "archimedes", "galilei", "morton", "ohnesorge", "dean", "rossby", "ekman", "cauchy", "stokes_number", "hartmann",
        "prandtl", "nusselt", "biot", "peclet", "stanton", "fourier", "jakob", "stefan", "graetz", "boiling",
        "schmidt", "sherwood", "lewis", "mass_peclet", "damkohler", "thiele_modulus", "mass_stanton", "mass_biot",
        "dimension_power", "dimension_product", "dimension_quotient", "echelon_form",
        "rational_new", "rational_checked_add", "rational_checked_sub", "rational_checked_mul", "rational_checked_div", "rational_checked_neg", "version",
        "rank", "product_dimension", "format_dimension", "parse_dimension", "nullspace_basis", "default_repeating", "repeating_by_preference", "is_repeating_set", "pi_groups", "pi_value", "prototype_value"
    };
    int missing = 0;
    for (size_t i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        char proc[80]; (void)snprintf(proc, sizeof(proc), "xll_%s", required[i]);
        int registered = 0;
        for (size_t j = 0; j < sizeof(rows) / sizeof(rows[0]); ++j) { if (strcmp(proc, rows[j].proc) == 0 && rows[j].seen == 1) { registered = 1; } }
        if (registered == 0 || GetProcAddress(dll, proc) == NULL) { (void)fprintf(stderr, "Missing UDF for rm_dimensional_%s\n", required[i]); ++missing; }
    }
    return missing;
}

/* Given generated R records, call the registered entry point and compare bits. */
typedef XLOPER12 *(WINAPI *Two)(double, double);
typedef XLOPER12 *(WINAPI *Three)(double, double, double);
typedef XLOPER12 *(WINAPI *Four)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Pair)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Format)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Prototype)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
static size_t unhex(char *text, double out[1024]) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        char *end = NULL; uint64_t bits = strtoull(part, &end, 16);
        if (strlen(part) != 16 || end == part || *end != '\0' || n == 1024) { return 1025; }
        memcpy(&out[n], &bits, sizeof(bits)); ++n;
    }
    return n;
}
static XLOPER12 vector(XLOPER12 *cells_out, const double *values, size_t n) {
    for (size_t i = 0; i < n; ++i) { cells_out[i].xltype = xltypeNum; cells_out[i].val.num = values[i]; }
    XLOPER12 v = {.xltype = xltypeMulti}; v.val.array.lparray = cells_out; v.val.array.rows = 1; v.val.array.columns = (int32_t)n; return v;
}
static XLOPER12 *invoke_similarity(HMODULE dll, const char *proc, const char *name, const double *a, size_t n) {
    static XLOPER12 storage[3][1024]; static XLOPER12 v[3];
        if (n == 0 || !(a[0] >= 0 && a[0] <= 146)) { return NULL; }
        size_t k = (size_t)a[0]; size_t head = 1 + 2*k;
        if (n < head+k) { return NULL; }
        v[0] = vector(storage[0], a+1, 2*k); v[1] = vector(storage[1], a+head, k);
        if (strcmp(name, "pi_value") == 0) { LOAD(Pair, f, proc); return f(&v[0], &v[1]); }
        if (n != head+2*k+1) { return NULL; }
        v[2] = vector(storage[2], a+head+k, k); LOAD(Prototype, f, proc); return f(&v[0], &v[1], &v[2], a[n-1]);
}
static XLOPER12 *invoke_exact(HMODULE dll, const char *proc, const char *name, const double *a, size_t n) {
    static XLOPER12 storage[2][1024]; static XLOPER12 v[2];
    if (strcmp(name, "dimension_power") == 0) {
        if (n != 8) { return NULL; } v[0] = vector(storage[0], a, 7); LOAD(Format, f, proc); return f(&v[0], a[7]);
    }
    if (strcmp(name, "dimension_product") == 0 || strcmp(name, "dimension_quotient") == 0) {
        if (n != 14) { return NULL; }
        v[0] = vector(storage[0], a, 7); v[1] = vector(storage[1], a+7, 7);
        LOAD(Pair, f, proc); return f(&v[0], &v[1]);
    }
    if (strncmp(name, "rational_checked_", 17) == 0) {
        v[0] = vector(storage[0], a, n >= 2 ? 2 : n);
        if (strcmp(name, "rational_checked_neg") == 0) { LOAD(One, f, proc); return f(&v[0]); }
        if (n != 4) { return NULL; } v[1] = vector(storage[1], a+2, 2);
        LOAD(Pair, f, proc); return f(&v[0], &v[1]);
    }
    if (strcmp(name, "echelon_form") == 0) {
        v[0] = vector(storage[0], a, n); LOAD(One, f, proc); return f(&v[0]);
    }
    return NULL;
}
static XLOPER12 *invoke_list(HMODULE dll, const char *proc, const char *name, const double *a, size_t n) {
    static XLOPER12 storage[3][1024]; static XLOPER12 v[3]; XCHAR text[1025] = {0};
    if (strcmp(name, "parse_dimension") == 0 || strcmp(name, "find") == 0) {
        char bytes[1024] = {0}; if (n > sizeof(bytes)) { return NULL; }
        for (size_t i = 0; i < n; ++i) { bytes[i] = (char)(unsigned char)a[i]; }
        int chars = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, bytes, (int)n, (wchar_t *)(text+1), 1024);
        if (chars == 0 && n != 0) { return NULL; }
        text[0] = (XCHAR)chars; v[0].xltype = xltypeStr; v[0].val.str = text;
        LOAD(One, f, proc); return f(&v[0]);
    }
    if (strcmp(name, "format_dimension") == 0) {
        if (n != 8) { return NULL; } v[0] = vector(storage[0], a, 7); LOAD(Format, f, proc); return f(&v[0], a[7]);
    }
    if (strcmp(name, "pi_value") == 0 || strcmp(name, "prototype_value") == 0) { return invoke_similarity(dll, proc, name, a, n); }
    if (strcmp(name, "rank") == 0 || strcmp(name, "nullspace_basis") == 0 || strcmp(name, "default_repeating") == 0) {
        v[0] = vector(storage[0], a, n); LOAD(One, f, proc); return f(&v[0]);
    }
    if (n == 0 || !(a[0] >= 0 && a[0] <= 146)) { return NULL; }
    size_t head = 1 + 7*(size_t)a[0]; if (head > n) { return NULL; }
    v[0] = vector(storage[0], a+1, head-1); v[1] = vector(storage[1], a+head, n-head);
    LOAD(Pair, f, proc); return f(&v[0], &v[1]);
}
static XLOPER12 *invoke(HMODULE dll, size_t row, const double *a, size_t n) {
    const char *proc = rows[row].proc;
    if (strcmp(rows[row].type, TYPE_CATALOG) == 0) { LOAD(Zero, f, proc); return f(); }
    if (strcmp(rows[row].type, TYPE_TWO) == 0 && n == 2) { LOAD(Two, f, proc); return f(a[0], a[1]); }
    if (strcmp(rows[row].type, TYPE_THREE) == 0 && n == 3) { LOAD(Three, f, proc); return f(a[0], a[1], a[2]); }
    if (strcmp(rows[row].type, TYPE_FOUR) == 0 && n == 4) { LOAD(Four, f, proc); return f(a[0], a[1], a[2], a[3]); }
    if (strcmp(rows[row].type, TYPE_FIVE) == 0 && n == 5) { LOAD(Five, f, proc); return f(a[0], a[1], a[2], a[3], a[4]); }
    if (strcmp(rows[row].type, TYPE_SIX) == 0 && n == 6) { LOAD(Six, f, proc); return f(a[0], a[1], a[2], a[3], a[4], a[5]); }
    if (strncmp(proc+4, "dimension_", 10) == 0 || strncmp(proc+4, "rational_", 9) == 0 || strcmp(proc+4, "echelon_form") == 0) {
        return invoke_exact(dll, proc, proc+4, a, n);
    }
    return invoke_list(dll, proc, proc+4, a, n);
}
static int bits_equal(double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; memcpy(&av, &a, sizeof(av)); memcpy(&bv, &b, sizeof(bv)); return av == bv;
}
static int compare_text(const XLOPER12 *actual, const double *expected, size_t n) {
    char bytes[4096]; int count = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, (const wchar_t *)(actual->val.str+1), actual->val.str[0], bytes, (int)sizeof(bytes), NULL, NULL);
    if (count < 0 || (size_t)count != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if ((double)(unsigned char)bytes[i] != expected[i]) { return 0; } } return 1;
}
static int compare(const XLOPER12 *actual, const double *expected, size_t n, int32_t status) {
    if (actual == NULL) { return 0; }
    if (status != 0) {
        int kind = status & 255; int error_code = kind == 1 || kind == 2 ? xlerrNum : xlerrValue;
        return actual->xltype == xltypeErr && actual->val.err == error_code;
    }
    if (actual->xltype == xltypeNum) { return n == 1 && bits_equal(actual->val.num, expected[0]) != 0; }
    if (actual->xltype == xltypeStr) { return compare_text(actual, expected, n); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns < 0 || (size_t)actual->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &actual->val.array.lparray[i];
        if (cell->xltype != xltypeNum || bits_equal(cell->val.num, expected[i]) == 0) { return 0; }
    }
    return 1;
}
typedef struct { size_t total; size_t checked; size_t skipped; size_t differences; size_t hits[sizeof(rows)/sizeof(rows[0])]; } Replay;
static size_t registered_row(const char *name) {
    size_t row = 0; for (; row < sizeof(rows)/sizeof(rows[0]); ++row) { if (strcmp(rows[row].proc+4, name) == 0) { break; } } return row;
}
static void exact_echelon(HMODULE dll, const double *values, size_t count);
static void replay_line(HMODULE dll, char *line, Replay *r) {
    char *fields[8]; char *context = NULL; size_t count = 0;
    for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && count < 8; part = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = part; }
    if (count != 8) { ++r->differences; return; }
    if (strcmp(fields[1], "f64") != 0) { return; }
    size_t row = registered_row(fields[2]);
    if (row == sizeof(rows)/sizeof(rows[0])) { ++r->skipped; return; }
    double a[1024] = {0}; double expected[1024] = {0}; size_t an = unhex(fields[4], a); size_t en = unhex(fields[5], expected);
    int32_t status = (int32_t)strtol(fields[6], NULL, 10); int ok = 0;
    if (an <= 1024 && en <= 1024) { ok = compare(invoke(dll, row, a, an), expected, en, status); }
    if (status == 0 && an <= 112 && strcmp(fields[2], "rank") == 0) { exact_echelon(dll, a, an); }
    ++r->checked; if (status == 0 && ok != 0) { ++r->hits[row]; }
    if (ok == 0) {
        if (r->differences < 10) { (void)fprintf(stderr, "Replay differs: %s %s status %ld\n", fields[2], fields[3], (long)status); } ++r->differences;
    }
}
static int replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    char line[65536]; Replay r = {0}; size_t end_count = 0; int ended = 0;
    while (fgets(line, (int)sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end_count = (size_t)strtoull(line+4, NULL, 10); ended = 1; continue; }
        if (strncmp(line, "R\t", 2) == 0) { ++r.total; replay_line(dll, line, &r); }
        if (strncmp(line, "B\t", 2) == 0) { replay_line(dll, line, &r); }
    }
    if (ferror(file) != 0 || ended == 0 || r.total != end_count || r.checked == 0) { ++r.differences; }
    (void)fclose(file);
    /* Version is checked against C metadata; echelon is checked for every valid rank replay. */
    for (size_t i = 0; i < sizeof(rows)/sizeof(rows[0]); ++i) { if (r.hits[i] == 0 && strcmp(rows[i].proc, "xll_version") != 0 && strcmp(rows[i].proc, "xll_echelon_form") != 0) { (void)fprintf(stderr, "No valid replay for %s\n", rows[i].proc); ++r.differences; } }
    (void)printf("XLL replay: %llu lines, %llu f64 checked, %llu unregistered, %llu differences\n", (unsigned long long)r.total, (unsigned long long)r.checked, (unsigned long long)r.skipped, (unsigned long long)r.differences);
    return r.differences == 0 ? 0 : 1;
}
/* Given malformed Excel arguments, reject them before integer casts or reads. */
static void replay_edges(HMODULE dll) {
    double values[1024] = {0}; char none[] = "-"; char bad_hex[] = "xyz";
    check(unhex(none, values) == 0); check(unhex(bad_hex, values) == 1025);
    XLOPER12 num = {.val.num = -0.0, .xltype = xltypeNum}; double positive_zero = 0.0;
    check(compare(&num, &positive_zero, 1, 0) == 0);
    XLOPER12 err = {.val.err = xlerrValue, .xltype = xltypeErr};
    check(compare(&err, values, 0, 3) == 1); check(compare(&err, values, 0, 1) == 0);
    LOAD(One, rank, "xll_rank"); LOAD(Pair, product, "xll_product_dimension"); LOAD(Format, format, "xll_format_dimension");
    XLOPER12 cells_in[7]; const double dimension[7] = {0}; XLOPER12 input = vector(cells_in, dimension, 7);
    error(rank(NULL)); error(product(&input, NULL)); error(format(&input, 1.5));
    cells_in[0].val.num = 0.5; error(rank(&input)); error(rank(&err));
    input.val.array.rows = -1; error(rank(&input)); input.val.array.rows = 1; input.val.array.lparray = NULL; error(rank(&input));
}
