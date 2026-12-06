/* Included by harness.c: check the guide against registered, exported UDFs. */
static int docs_read_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}
static int docs_find_line(FILE *file, const char *wanted) {
    char line[4096];
    while (docs_read_line(file, line, sizeof(line)) != 0) {
        if (strcmp(line, wanted) == 0) { return 1; }
    }
    return 0;
}
static int docs_functions(FILE *file) {
    char line[4096];
    unsigned int seen[sizeof(rows) / sizeof(rows[0])] = {0};
    int failed = 0;
    if (fseek(file, 0, SEEK_SET) != 0) { return 1; }
    while (docs_read_line(file, line, sizeof(line)) != 0) {
        if (strncmp(line, "| `DIMENSIONAL.", 14) != 0) { continue; }
        int matched = 0;
        for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
            char prefix[96];
            (void)snprintf(prefix, sizeof(prefix), "| `%s` |", rows[i].name);
            if (strncmp(line, prefix, strlen(prefix)) == 0) {
                ++seen[i];
                matched = 1;
            }
        }
        if (matched == 0) {
            (void)fprintf(stderr, "XLL document unknown function: %s\n", line);
            failed = 1;
        }
    }
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (seen[i] != 1 || rows[i].seen != 1) {
            (void)fprintf(stderr, "XLL document must name registered %s exactly once\n", rows[i].name);
            failed = 1;
        }
    }
    return failed;
}
static void docs_number(char *line, size_t capacity, const char *formula, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) {
        (void)snprintf(line, capacity, "%s | unexpected result", formula);
        return;
    }
    /* Alternate form keeps trailing zeros: exactly 12 significant digits. */
    (void)snprintf(line, capacity, "%s | %#.12g", formula, value->val.num);
}
static void docs_example(HMODULE dll, char lines[4][160]) {
    LOAD(Four, reynolds, "xll_reynolds");
    LOAD(Three, nusselt, "xll_nusselt");
    LOAD(Two, schmidt, "xll_schmidt");
    docs_number(lines[0], 160, "=DIMENSIONAL.REYNOLDS(2,3,4,2)", reynolds(2, 3, 4, 2));
    docs_number(lines[1], 160, "=DIMENSIONAL.NUSSELT(10,2,4)", nusselt(10, 2, 4));
    docs_number(lines[2], 160, "=DIMENSIONAL.SCHMIDT(2,3)", schmidt(2, 3));
    const XLOPER12 *bad = reynolds(2, 3, 4, 0);
    const char *text = bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum ? "#NUM!" : "unexpected result";
    (void)snprintf(lines[3], 160, "=DIMENSIONAL.REYNOLDS(2,3,4,0) | %s", text);
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
}
static int docs_compare(FILE *file, char example[4][160]) {
    char line[4096];
    if (fseek(file, 0, SEEK_SET) != 0) { return 1; }
    if (docs_find_line(file, "<!-- expected output of the XLL harness example -->") == 0 ||
        docs_find_line(file, "```text") == 0) {
        (void)fprintf(stderr, "XLL document missing example marker or text block\n");
        return 1;
    }
    for (size_t i = 0; i < 5; ++i) {
        const char *actual = i < 4 ? example[i] : "```";
        if (docs_read_line(file, line, sizeof(line)) == 0) { (void)strcpy(line, "<end of file>"); }
        if (strcmp(line, actual) != 0) {
            (void)fprintf(stderr, "XLL document example line %llu differs:\n  document: %s\n  harness:  %s\n",
                          (unsigned long long)(i + 1), line, actual);
            return 1;
        }
    }
    return 0;
}
/* Given the guide, the registered ids and the exported example must agree. */
static int docs_check(HMODULE dll) {
    char example[4][160];
    docs_example(dll, example);
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) {
        (void)fprintf(stderr, "Missing XLL document: docs/excel-xll.md\n");
        return 1;
    }
    int failed = docs_functions(file);
    failed += docs_compare(file, example);
    if (ferror(file) != 0) { failed = 1; }
    (void)fclose(file);
    return failed;
}
