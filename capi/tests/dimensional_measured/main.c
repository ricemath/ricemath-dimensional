/* C99 test of the _u and _f32_u exports. The scenario is argv[1]; argv[2] is the reference file.
 * table.h is made by the Rust driver capi/tests/dimensional_measured.rs. Exit 0 when all checks
 * pass, else 1. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_dimensional_uncertain.h"
#include "table.h"

#define MAX_IN 8
#define ROW_MAX 8192
#define SENTINEL 777.5

/* 0 when the condition holds, else 1 and a message. */
static int chk(int cond, const char *what)
{
    if (cond) {
        return 0;
    }
    (void)fprintf(stderr, "check failed: %s\n", what);
    return 1;
}

/* The entry of a function; a missing name stops the test. */
static const struct entry *find(const char *name)
{
    size_t i;
    for (i = 0; i < sizeof TABLE / sizeof TABLE[0]; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return &TABLE[i];
        }
    }
    (void)fprintf(stderr, "no export for %s\n", name);
    exit(2);
}

/* 1 when a is within the relative tolerance of e. */
static int near(double a, double e, double rtol)
{
    return fabs(a - e) <= (rtol * fabs(e)) + 1e-300;
}

static int same(double a, double b)
{
    uint64_t x = 0;
    uint64_t y = 0;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same32(float a, float b)
{
    uint32_t x = 0;
    uint32_t y = 0;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}

/* The number of comma separated numbers read from text into out. */
static int parse_list(const char *text, double *out, int max)
{
    int n = 0;
    char *end = NULL;
    while (n < max) {
        out[n] = strtod(text, &end);
        n++;
        if (*end != ',') {
            break;
        }
        text = end + 1;
    }
    return n;
}

/* One row of the reference file. */
struct row {
    const struct entry *e;
    double v[MAX_IN];
    double u[MAX_IN];
    double g[MAX_IN];
    double r;
    double sd;
    double rtol;
    int n;
};

static int split(char *line, char **field)
{
    int k = 1;
    field[0] = line;
    for (; *line != '\0' && k < 7; line++) {
        if (*line == '\t') {
            *line = '\0';
            field[k] = line + 1;
            k++;
        }
    }
    return k;
}

static int read_row(char *line, struct row *row)
{
    char *field[7];
    if (line[0] == '#' || split(line, field) < 7) {
        return 0;
    }
    row->e = find(field[0]);
    row->n = parse_list(field[1], row->v, MAX_IN);
    (void)parse_list(field[2], row->u, MAX_IN);
    row->r = strtod(field[3], NULL);
    (void)parse_list(field[4], row->g, MAX_IN);
    row->sd = strtod(field[5], NULL);
    row->rtol = strtod(field[6], NULL);
    return 1;
}

/* Checks one independent reference row through the measured calls and the propagation call. */
static int check_row(const struct row *row)
{
    rm_measured_out m = {0.0, 0.0, -1};
    rm_measured_out_f32 m32 = {0.0f, 0.0f, -1};
    double plain = 0.0;
    float plain32 = 0.0f;
    double pv = 0.0;
    double ps = 0.0;
    int32_t pn = 0;
    double grad[MAX_IN];
    int bad = 0;
    bad += chk(row->n == row->e->n, "row arity");
    bad += chk(row->e->meas(row->v, row->u, &m) == 0, "status");
    bad += chk(row->e->plain(row->v, &plain) == 0, "plain status");
    bad += chk(same(plain, m.value), "nominal bits");
    bad += chk(near(m.std_dev, row->sd, row->rtol), "std_dev");
    bad += chk(row->e->prop(row->v, row->u, NULL, &pv, &ps, &pn, grad, NULL) == 0, "prop status");
    bad += chk(same(pv, m.value) && same(ps, m.std_dev) && pn == m.note, "agrees with propagation");
    bad += chk(row->e->meas32(row->v, row->u, &m32) == 0, "f32 status");
    bad += chk(row->e->plain32(row->v, &plain32) == 0, "f32 plain status");
    bad += chk(same32(plain32, m32.value), "f32 nominal bits");
    if (row->sd == 0.0) {
        bad += chk(m32.std_dev == 0.0f, "f32 zero std_dev");
    } else {
        bad += chk(near((double)m32.std_dev, row->sd, 1e-3), "f32 std_dev");
    }
    return bad;
}

static int replay(const char *path)
{
    char line[ROW_MAX];
    struct row row;
    FILE *f = fopen(path, "r");
    int bad = 0;
    int rows = 0;
    if (f == NULL) {
        return 1;
    }
    while (fgets(line, (int)sizeof line, f) != NULL) {
        if (read_row(line, &row) && row.r == 0.0) {
            bad += check_row(&row);
            rows++;
        }
    }
    (void)fclose(f);
    return bad + chk(rows > 50, "row count");
}

static int note_report(void)
{
    const struct entry *e = find("mass::schmidt");
    const double v[2] = {1.0, 3.0};
    double u[2] = {0.6, 0.0};
    rm_measured_out a = {0.0, 0.0, 0};
    rm_measured_out_f32 b = {0.0f, 0.0f, 0};
    int bad = 0;
    bad += chk(e->meas(v, u, &a) == 0, "status");
    bad += chk(a.note == RM_DIMENSIONAL_NOTE_NEAR_LIMIT + 256, "near limit note");
    bad += chk(strcmp(rm_dimensional_note_text(a.note), "near_limit") == 0, "note text");
    bad += chk(RM_DIMENSIONAL_NOTE_INPUT(a.note) == 0, "note input");
    bad += chk(e->meas32(v, u, &b) == 0 && b.note == a.note, "f32 note");
    u[0] = 0.1;
    u[1] = 7.0;
    bad += chk(e->meas(v, u, &a) == 0 && RM_DIMENSIONAL_NOTE_INPUT(a.note) == 1, "second input");
    u[1] = 0.1;
    bad += chk(e->meas(v, u, &a) == 0 && a.note == 0, "no note");
    return bad;
}

/* Fills the outputs with a sentinel. */
static void prefill(rm_measured_out *o, rm_measured_out_f32 *o32)
{
    o->value = SENTINEL;
    o->std_dev = SENTINEL;
    o->note = 99;
    o32->value = (float)SENTINEL;
    o32->std_dev = (float)SENTINEL;
    o32->note = 99;
}

static int untouched(const rm_measured_out *o, const rm_measured_out_f32 *o32)
{
    return o->value == SENTINEL && o->std_dev == SENTINEL && o->note == 99 &&
           o32->value == (float)SENTINEL && o32->std_dev == (float)SENTINEL && o32->note == 99;
}

static int invalid(void)
{
    const struct entry *e = find("flow::reynolds");
    const double v[4] = {1.25, 1.625, 2.0, 2.375};
    double u[4] = {0.01, 0.01, 0.01, 0.01};
    const double bad_sd[3] = {-1.0, NAN, INFINITY};
    rm_dimensional_error_detail d;
    rm_measured_out o;
    rm_measured_out_f32 o32;
    int bad = 0;
    int i;
    int k;
    for (i = 0; i < 4; i++) {
        for (k = 0; k < 3; k++) {
            int32_t code;
            double saved = u[i];
            u[i] = bad_sd[k];
            prefill(&o, &o32);
            code = e->meas_d(v, u, &o, &d);
            bad += chk(code == RM_DIMENSIONAL_BAD_STD_DEV + (256 * (i + 1)), "bad std_dev code");
            bad += chk(d.code == code && strcmp(d.field, "std_dev") == 0, "bad std_dev field");
            code = e->meas32_d(v, u, &o32, &d);
            bad += chk(code == RM_DIMENSIONAL_BAD_STD_DEV + (256 * (i + 1)), "f32 bad std_dev code");
            bad += chk(untouched(&o, &o32), "outputs unchanged after bad std_dev");
            u[i] = saved;
        }
    }
    {
        /* v is the second parameter and must not be negative. */
        double w[4] = {1.25, -1.0, 2.0, 2.375};
        int32_t code;
        prefill(&o, &o32);
        code = e->meas_d(w, u, &o, &d);
        bad += chk(code == RM_DIMENSIONAL_INVALID_INPUT + 512, "invalid nominal code");
        bad += chk(strcmp(d.field, "v") == 0, "invalid nominal field");
        bad += chk(e->meas32_d(w, u, &o32, &d) == RM_DIMENSIONAL_INVALID_INPUT + 512, "f32 invalid nominal");
        bad += chk(untouched(&o, &o32), "outputs unchanged after invalid nominal");
    }
    bad += chk(e->meas_null(v, u, &d) == RM_DIMENSIONAL_NULL_POINTER + (256 * 5), "null out code");
    bad += chk(strcmp(d.field, "out") == 0, "null out field");
    bad += chk(e->meas32_null(v, u, &d) == RM_DIMENSIONAL_NULL_POINTER + (256 * 5), "f32 null out code");
    {
        /* A jump of the only output: the Eckert number across a zero temperature difference. */
        const struct entry *k2 = find("convection::eckert");
        const double w[3] = {2.0, 4.0, 0.01};
        const double s[3] = {0.0, 0.0, 0.1};
        prefill(&o, &o32);
        bad += chk(k2->meas_d(w, s, &o, &d) == RM_DIMENSIONAL_UNAVAILABLE, "unavailable code");
        bad += chk(k2->meas32_d(w, s, &o32, &d) == RM_DIMENSIONAL_UNAVAILABLE, "f32 unavailable code");
        bad += chk(untouched(&o, &o32), "outputs unchanged after a jump");
    }
    return bad;
}

/* The worker of the thread scenario. */
static void *worker(void *arg)
{
    const struct entry *e = find("mass::schmidt");
    const struct entry *r = find("flow::reynolds");
    long *bad = (long *)arg;
    int round;
    for (round = 0; round < 2000; round++) {
        const double v[2] = {1.0, 3.0};
        const double u[2] = {(round % 2) ? 0.6 : 0.01, 0.0};
        const double w[4] = {1.25, 1.625, 2.0, 2.375};
        const double s[4] = {0.01, 0.01, 0.01, 0.01};
        rm_measured_out a;
        rm_measured_out_f32 a32;
        double pv;
        double ps;
        int32_t pn;
        double g[2];
        if (e->meas(v, u, &a) != 0 || e->prop(v, u, NULL, &pv, &ps, &pn, g, NULL) != 0 ||
            !same(pv, a.value) || !same(ps, a.std_dev) || pn != a.note) {
            (*bad)++;
        }
        if (e->meas32(v, u, &a32) != 0 || (a32.note != a.note)) {
            (*bad)++;
        }
        if (round % 2 == 1 && a.note != RM_DIMENSIONAL_NOTE_NEAR_LIMIT + 256) {
            (*bad)++;
        }
        if (r->meas(w, s, &a) != 0 || a.note != 0) {
            (*bad)++;
        }
    }
    return NULL;
}

static int threads(void)
{
    pthread_t t[4];
    long bad[4] = {0, 0, 0, 0};
    int i;
    int total = 0;
    for (i = 0; i < 4; i++) {
        if (pthread_create(&t[i], NULL, worker, &bad[i]) != 0) {
            return 1;
        }
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        total += (int)bad[i];
    }
    return chk(total == 0, "concurrent results agree");
}

int main(int argc, char **argv)
{
    int bad;
    if (argc < 2) {
        return 2;
    }
    if (strcmp(argv[1], "replay") == 0 && argc > 2) {
        bad = replay(argv[2]);
    } else if (strcmp(argv[1], "note") == 0) {
        bad = note_report();
    } else if (strcmp(argv[1], "invalid") == 0) {
        bad = invalid();
    } else if (strcmp(argv[1], "threads") == 0) {
        bad = threads();
    } else {
        return 2;
    }
    return bad == 0 ? 0 : 1;
}
