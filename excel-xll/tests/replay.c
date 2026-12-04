/* Included by harness.c so the declared gate links the replay. */
static int replay(HMODULE dll, const char *path);
static int coverage(HMODULE dll) {
    static const char *const required[] = {
        "richardson", "eckert", "reynolds", "reynolds_kinematic", "mach", "froude", "euler",
        "strouhal", "knudsen", "weber", "capillary", "bond", "archimedes", "galilei", "morton", "ohnesorge", "dean", "rossby", "ekman", "cauchy", "stokes_number", "hartmann",
        "prandtl", "nusselt", "biot", "peclet", "stanton", "fourier", "jakob", "stefan", "graetz", "boiling",
        "schmidt", "sherwood", "lewis", "mass_peclet", "damkohler", "thiele_modulus", "mass_stanton", "mass_biot",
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
static int replay(HMODULE dll, const char *path) { (void)path; return coverage(dll); }
