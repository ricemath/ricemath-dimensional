/* C99 test of the _propagate exports. Scenario in argv[1]; argv[2] is the reference file;
 * table.h is made by the Rust driver from the reference rows and the header. */
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_dimensional_uncertain.h"
#include "table.h"

static int failures = 0;
#define CHECK(cond) do { if (!(cond)) { failures++; \
    fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #cond); } } while (0)

static const struct entry *find(const char *name)
{
    size_t i;
    for (i = 0; i < sizeof TABLE / sizeof TABLE[0]; i++)
        if (strcmp(TABLE[i].name, name) == 0) return &TABLE[i];
    return NULL;
}

static int near(double a, double e, double rtol)
{
    return fabs(a - e) <= rtol * fabs(e) + 1e-300;
}

static int parse_list(const char *text, double *out, int max)
{
    int n = 0;
    char *end;
    while (n < max) {
        out[n++] = strtod(text, &end);
        if (*end != ',') break;
        text = end + 1;
    }
    return n;
}

static int call(const struct entry *e, const double *v, const double *u, const double *corr,
                double *val, double *sd, int32_t *note, double *grad)
{
    return e->prop(v, u, corr, val, sd, note, grad, NULL);
}

static void fill_corr(double *m, int n, double r)
{
    int i, j;
    for (i = 0; i < n; i++) for (j = 0; j < n; j++) m[i * n + j] = i == j ? 1.0 : r;
}

static void replay(const char *path)
{
    char line[8192];
    FILE *f = fopen(path, "r");
    int rows = 0;
    if (!f) { failures++; return; }
    while (fgets(line, sizeof line, f)) {
        char *field[8];
        int k = 0;
        char *p = line;
        double v[8], u[8], g[8], grad[8], corr[64], plain, val, sd, rtol, r, expect_sd;
        int32_t note = -1;
        int n, i, code;
        const struct entry *e;
        if (line[0] == '#') continue;
        field[k++] = p;
        while (*p && k < 8) { if (*p == '\t') { *p = 0; field[k++] = p + 1; } p++; }
        if (k < 7) continue;
        e = find(field[0]);
        if (!e) { fprintf(stderr, "no export for %s\n", field[0]); failures++; continue; }
        n = parse_list(field[1], v, 8);
        parse_list(field[2], u, 8);
        r = strtod(field[3], NULL);
        parse_list(field[4], g, 8);
        expect_sd = strtod(field[5], NULL);
        rtol = strtod(field[6], NULL);
        CHECK(n == e->n);
        fill_corr(corr, n, r);
        code = call(e, v, u, corr, &val, &sd, &note, grad);
        CHECK(code == 0);
        CHECK(e->plain(v, &plain) == 0);
        CHECK(memcmp(&plain, &val, sizeof val) == 0);
        CHECK(near(sd, expect_sd, rtol));
        for (i = 0; i < n; i++) {
            if (!near(grad[i], g[i], rtol)) fprintf(stderr, "%s grad %d: %g vs %g\n", field[0], i, grad[i], g[i]);
            CHECK(near(grad[i], g[i], rtol));
        }
        rows++;
    }
    fclose(f);
    CHECK(rows > 100);
}

static void covariance(void)
{
    const struct entry *e = find("flow::reynolds");
    double v[4] = {1.25, 1.625, 2.0, 2.375}, u[4] = {0.01, 0.02, 0.03, 0.04};
    double r[16] = {1, .3, -.2, .1,  .3, 1, .5, -.4,  -.2, .5, 1, .25,  .1, -.4, .25, 1};
    double id[16], val, sd, sd_null, sd_id, grad[4], var = 0;
    int32_t note;
    int i, j;
    CHECK(e != NULL);
    CHECK(call(e, v, u, r, &val, &sd, &note, grad) == 0);
    for (i = 0; i < 4; i++) for (j = 0; j < 4; j++) var += grad[i] * grad[j] * u[i] * u[j] * r[i * 4 + j];
    CHECK(near(sd * sd, var, 1e-12));
    fill_corr(id, 4, 0.0);
    CHECK(call(e, v, u, NULL, &val, &sd_null, &note, grad) == 0);
    CHECK(call(e, v, u, id, &val, &sd_id, &note, grad) == 0);
    CHECK(memcmp(&sd_null, &sd_id, sizeof sd) == 0);
    {   /* all exact: zero deviation, full gradient still present */
        double z[4] = {0, 0, 0, 0};
        CHECK(call(e, v, z, r, &val, &sd, &note, grad) == 0);
        CHECK(sd == 0.0);
        CHECK(grad[0] != 0.0 && grad[3] != 0.0);
    }
    {   /* a temperature difference: the dt gradient is -v^2 / (cp dt^2) */
        const struct entry *k = find("convection::eckert");
        double w[3] = {2.0, 4.0, 0.5}, s[3] = {0, 0, 0.01};
        CHECK(k != NULL && call(k, w, s, NULL, &val, &sd, &note, grad) == 0);
        CHECK(near(grad[2], -w[0] * w[0] / (w[1] * w[2] * w[2]), 1e-12));
        CHECK(near(sd, fabs(grad[2]) * 0.01, 1e-12));
    }
}

static void limits(void)
{
    const struct entry *e = find("mass::schmidt");
    double v[2] = {1.0, 3.0}, u[2] = {0.6, 0.0}, val, sd, grad[2];
    int32_t note = -1;
    CHECK(e != NULL);
    CHECK(call(e, v, u, NULL, &val, &sd, &note, grad) == 0);
    CHECK(note == RM_DIMENSIONAL_NOTE_NEAR_LIMIT + 256 * 1);
    CHECK(RM_DIMENSIONAL_NOTE_INPUT(note) == 0);
    CHECK(near(val, 1.0 / 3.0, 1e-15) && near(sd, 0.2, 1e-12) && near(grad[0], 1.0 / 3.0, 1e-12));
    u[0] = 0.1; u[1] = 7.0;
    CHECK(call(e, v, u, NULL, &val, &sd, &note, grad) == 0);
    CHECK(RM_DIMENSIONAL_NOTE_INPUT(note) == 1);
    u[0] = 0.1; u[1] = 0.1;
    CHECK(call(e, v, u, NULL, &val, &sd, &note, grad) == 0);
    CHECK(note == 0);
}

/* The in-scope products have only smooth representation seams (step 0): the gradient is the
 * analytic one with no scaling, and several simultaneous near-limit inputs do not mix slopes. */
static void corners(void)
{
    const struct entry *e = find("flow::reynolds");
    double v[4] = {1.0, 1.0, 1.0, 1.0}, u[4] = {0.6, 0.0, 0.7, 0.0}, val, sd, grad[4];
    int32_t note = -1;
    CHECK(e != NULL);
    CHECK(call(e, v, u, NULL, &val, &sd, &note, grad) == 0);
    CHECK(RM_DIMENSIONAL_NOTE_KIND(note) == RM_DIMENSIONAL_NOTE_NEAR_LIMIT);
    CHECK(RM_DIMENSIONAL_NOTE_INPUT(note) == 0);
    CHECK(grad[0] == 1.0 && grad[1] == 1.0 && grad[2] == 1.0 && grad[3] == -1.0);
    CHECK(near(sd, sqrt(0.6 * 0.6 + 0.7 * 0.7), 1e-12));
}

static void jumps(void)
{
    const struct entry *e = find("convection::eckert");
    double v[3] = {2.0, 4.0, 0.01}, u[3] = {0.0, 0.0, 0.02}, val = 7, sd = 8, grad[3] = {9, 9, 9};
    int32_t note = 10;
    int code = call(e, v, u, NULL, &val, &sd, &note, grad);
    CHECK(code == RM_DIMENSIONAL_UNAVAILABLE);
    CHECK(val == 7 && sd == 8 && note == 10 && grad[0] == 9 && grad[1] == 9 && grad[2] == 9);
}

static void invalid(void)
{
    const struct entry *e = find("flow::mach");
    double v[2] = {6.0, 3.0}, u[2] = {0.1, 0.1};
    double val = 7, sd = 8, grad[2] = {9, 9};
    int32_t note = 10;
    rm_dimensional_error_detail d;
    double bad[3] = {-1.0, INFINITY, NAN};
    int i;
#define UNTOUCHED() (val == 7 && sd == 8 && note == 10 && grad[0] == 9 && grad[1] == 9)
    CHECK(e != NULL);
    for (i = 0; i < 3; i++) {
        u[1] = bad[i];
        memset(&d, 0, sizeof d);
        CHECK(e->prop(v, u, NULL, &val, &sd, &note, grad, &d) == RM_DIMENSIONAL_BAD_STD_DEV + 256 * 2);
        CHECK(strcmp(d.field, "std_dev") == 0);
        CHECK(UNTOUCHED());
    }
    u[1] = 0.1;
    {   /* a nominal error equals the plain call */
        double zero[2] = {6.0, 0.0}, plain;
        int expected = rm_dimensional_mach(zero[0], zero[1], &plain, NULL);
        CHECK(expected != 0);
        CHECK(e->prop(zero, u, NULL, &val, &sd, &note, grad, &d) == expected);
        CHECK(UNTOUCHED());
    }
    {   /* a matrix that is not symmetric */
        double m[4] = {1, 0.5, 0.2, 1};
        CHECK(e->prop(v, u, m, &val, &sd, &note, grad, &d) == RM_DIMENSIONAL_BAD_CORRELATION + 256 * 3);
        CHECK(UNTOUCHED());
    }
    CHECK(e->prop(NULL, u, NULL, &val, &sd, &note, grad, &d) == 3 + 256 * 1);
    CHECK(e->prop(v, NULL, NULL, &val, &sd, &note, grad, &d) == 3 + 256 * 2);
    CHECK(e->prop(v, u, NULL, NULL, &sd, &note, grad, &d) == 3 + 256 * 4);
    CHECK(e->prop(v, u, NULL, &val, NULL, &note, grad, &d) == 3 + 256 * 5);
    CHECK(e->prop(v, u, NULL, &val, &sd, NULL, grad, &d) == 3 + 256 * 6);
    CHECK(UNTOUCHED());
    CHECK(e->prop(v, u, NULL, &val, &sd, &note, NULL, NULL) == 0);   /* NULL out_grad and detail */
}

struct job { const struct entry *e; double v[8], u[8], val, sd, grad[8]; int32_t note; int bad; };

static void *work(void *arg)
{
    struct job *j = arg;
    int k;
    for (k = 0; k < 2000; k++) {
        double val, sd, grad[8];
        int32_t note;
        int with = k % 2;
        if (call(j->e, j->v, j->u, NULL, &val, &sd, &note, with ? grad : NULL) != 0 ||
            memcmp(&val, &j->val, sizeof val) || memcmp(&sd, &j->sd, sizeof sd) || note != j->note ||
            (with && memcmp(grad, j->grad, sizeof(double) * (size_t)j->e->n)))
            j->bad++;
    }
    return NULL;
}

static void threads(void)
{
    const char *names[4] = {"flow::reynolds", "mass::schmidt", "convection::eckert", "heat::prandtl"};
    struct job jobs[4];
    pthread_t t[4];
    int i, k;
    for (i = 0; i < 4; i++) {
        jobs[i].e = find(names[i]);
        CHECK(jobs[i].e != NULL);
        for (k = 0; k < 8; k++) { jobs[i].v[k] = 1.5 + 0.25 * (double)(i + k); jobs[i].u[k] = 0.01 * (double)(i + 1); }
        jobs[i].bad = 0;
        CHECK(call(jobs[i].e, jobs[i].v, jobs[i].u, NULL, &jobs[i].val, &jobs[i].sd, &jobs[i].note, jobs[i].grad) == 0);
    }
    for (i = 0; i < 4; i++) pthread_create(&t[i], NULL, work, &jobs[i]);
    for (i = 0; i < 4; i++) { pthread_join(t[i], NULL); CHECK(jobs[i].bad == 0); }
}

int main(int argc, char **argv)
{
    const char *s = argc > 1 ? argv[1] : "";
    if (strcmp(s, "replay") == 0 && argc > 2) replay(argv[2]);
    else if (strcmp(s, "covariance") == 0) covariance();
    else if (strcmp(s, "limits") == 0) limits();
    else if (strcmp(s, "corners") == 0) corners();
    else if (strcmp(s, "jumps") == 0) jumps();
    else if (strcmp(s, "invalid") == 0) invalid();
    else if (strcmp(s, "threads") == 0) threads();
    else { fprintf(stderr, "unknown scenario\n"); return 2; }
    return failures ? 1 : 0;
}
