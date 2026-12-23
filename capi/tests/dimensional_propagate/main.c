/* C99 test of the _propagate exports. The scenario is argv[1]; argv[2] is the reference file.
 * table.h is made by the Rust driver capi/tests/dimensional_propagate.rs. Exit 0 when all
 * checks pass, else 1. */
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

/* 1 when the two doubles have the same bits. */
static int same(double a, double b)
{
    uint64_t x = 0;
    uint64_t y = 0;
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

/* One result of a call. */
struct result {
    int code;
    double value;
    double sd;
    int32_t note;
    double grad[MAX_IN];
};

/* Calls an export, with a gradient buffer when with_grad is set. */
static void call(const struct entry *e, const double *v, const double *u, const double *corr,
                 struct result *r, int with_grad)
{
    r->code = e->prop(v, u, corr, &r->value, &r->sd, &r->note, with_grad ? r->grad : NULL, NULL);
}

/* Fills an n by n row-major matrix with unit diagonal and off-diagonal r. */
static void fill_corr(double *m, int n, double r)
{
    int i;
    int j;
    for (i = 0; i < n; i++) {
        for (j = 0; j < n; j++) {
            m[(i * n) + j] = (i == j) ? 1.0 : r;
        }
    }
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

/* Splits a tab separated line into at most 7 fields; the count of fields. */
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

/* Reads a data line; 0 when it is a comment or short. */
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

/* Checks one reference row through its export. */
static int check_row(const struct row *row)
{
    struct result res;
    double corr[MAX_IN * MAX_IN];
    double plain = 0.0;
    int bad = 0;
    int i;
    bad += chk(row->n == row->e->n, "row arity");
    fill_corr(corr, row->n, row->r);
    call(row->e, row->v, row->u, corr, &res, 1);
    bad += chk(res.code == 0, "status");
    bad += chk(row->e->plain(row->v, &plain) == 0, "plain status");
    bad += chk(same(plain, res.value), "nominal bits");
    bad += chk(near(res.sd, row->sd, row->rtol), "std_dev");
    for (i = 0; i < row->n; i++) {
        bad += chk(near(res.grad[i], row->g[i], row->rtol), "gradient");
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
        if (read_row(line, &row)) {
            bad += check_row(&row);
            rows++;
        }
    }
    (void)fclose(f);
    return bad + chk(rows > 100, "row count");
}

/* The variance formula over all input pairs. */
static double pair_variance(const double *g, const double *u, const double *r, int n)
{
    double var = 0.0;
    int i;
    int j;
    for (i = 0; i < n; i++) {
        for (j = 0; j < n; j++) {
            var += g[i] * g[j] * u[i] * u[j] * r[(i * n) + j];
        }
    }
    return var;
}

static int covariance(void)
{
    const struct entry *e = find("flow::reynolds");
    const struct entry *k = find("convection::eckert");
    const double v[4] = {1.25, 1.625, 2.0, 2.375};
    const double u[4] = {0.01, 0.02, 0.03, 0.04};
    const double exact[4] = {0, 0, 0, 0};
    const double r[16] = {1, .3, -.2, .1, .3, 1, .5, -.4, -.2, .5, 1, .25, .1, -.4, .25, 1};
    const double w[3] = {2.0, 4.0, 0.5};
    const double s[3] = {0, 0, 0.01};
    double id[16];
    struct result a;
    struct result b;
    int bad = 0;
    call(e, v, u, r, &a, 1);
    bad += chk(a.code == 0 && near(a.sd * a.sd, pair_variance(a.grad, u, r, 4), 1e-12), "covariance");
    fill_corr(id, 4, 0.0);
    call(e, v, u, NULL, &a, 1);
    call(e, v, u, id, &b, 1);
    bad += chk(same(a.sd, b.sd), "NULL acts as identity");
    call(e, v, exact, r, &a, 1);
    bad += chk(a.code == 0 && a.sd == 0.0 && a.grad[0] != 0.0 && a.grad[3] != 0.0, "all exact");
    call(k, w, s, NULL, &a, 1);
    bad += chk(near(a.grad[2], -w[0] * w[0] / (w[1] * w[2] * w[2]), 1e-12), "dt gradient");
    bad += chk(near(a.sd, fabs(a.grad[2]) * 0.01, 1e-12), "dt deviation");
    return bad;
}

static int limits(void)
{
    const struct entry *e = find("mass::schmidt");
    const double v[2] = {1.0, 3.0};
    double u[2] = {0.6, 0.0};
    struct result a;
    int bad = 0;
    call(e, v, u, NULL, &a, 1);
    bad += chk(a.code == 0 && a.note == RM_DIMENSIONAL_NOTE_NEAR_LIMIT + 256, "near limit note");
    bad += chk(RM_DIMENSIONAL_NOTE_INPUT(a.note) == 0, "note input");
    bad += chk(near(a.value, 1.0 / 3.0, 1e-15) && near(a.sd, 0.2, 1e-12), "complete result");
    bad += chk(near(a.grad[0], 1.0 / 3.0, 1e-12), "complete gradient");
    u[0] = 0.1;
    u[1] = 7.0;
    call(e, v, u, NULL, &a, 1);
    bad += chk(a.code == 0 && RM_DIMENSIONAL_NOTE_INPUT(a.note) == 1, "second input");
    u[1] = 0.1;
    call(e, v, u, NULL, &a, 1);
    bad += chk(a.code == 0 && a.note == 0, "no note");
    return bad;
}

/* The in-scope products have only smooth representation seams (step 0): the gradient is the
 * analytic one with no scaling, and several simultaneous near-limit inputs do not mix slopes. */
static int corners(void)
{
    const struct entry *e = find("flow::reynolds");
    const double v[4] = {1.0, 1.0, 1.0, 1.0};
    const double u[4] = {0.6, 0.0, 0.7, 0.0};
    struct result a;
    int bad = 0;
    call(e, v, u, NULL, &a, 1);
    bad += chk(a.code == 0, "status");
    bad += chk(RM_DIMENSIONAL_NOTE_KIND(a.note) == RM_DIMENSIONAL_NOTE_NEAR_LIMIT, "note kind");
    bad += chk(RM_DIMENSIONAL_NOTE_INPUT(a.note) == 0, "first input");
    bad += chk(a.grad[0] == 1.0 && a.grad[1] == 1.0 && a.grad[2] == 1.0 && a.grad[3] == -1.0,
               "unscaled gradient");
    bad += chk(near(a.sd, sqrt((0.6 * 0.6) + (0.7 * 0.7)), 1e-12), "deviation");
    return bad;
}

/* A result that holds the sentinel values of the prefilled buffers. */
static void prefill(struct result *r)
{
    r->value = 7.0;
    r->sd = 8.0;
    r->note = 10;
    r->grad[0] = 9.0;
    r->grad[1] = 9.0;
    r->grad[2] = 9.0;
}

/* 1 when the sentinel values are still there. */
static int untouched(const struct result *r)
{
    return r->value == 7.0 && r->sd == 8.0 && r->note == 10 && r->grad[0] == 9.0 &&
           r->grad[1] == 9.0 && r->grad[2] == 9.0;
}

static int jumps(void)
{
    const struct entry *e = find("convection::eckert");
    const double v[3] = {2.0, 4.0, 0.01};
    const double u[3] = {0.0, 0.0, 0.02};
    struct result a;
    int bad = 0;
    prefill(&a);
    call(e, v, u, NULL, &a, 1);
    bad += chk(a.code == RM_DIMENSIONAL_UNAVAILABLE, "jump error");
    bad += chk(untouched(&a), "no result written");
    return bad;
}

/* The three kinds of invalid deviation name std_dev and write nothing. */
static int bad_deviations(const struct entry *e, const double *v)
{
    const double bad_value[3] = {-1.0, INFINITY, NAN};
    double u[2] = {0.1, 0.1};
    rm_dimensional_error_detail d;
    struct result a;
    int bad = 0;
    int i;
    for (i = 0; i < 3; i++) {
        u[1] = bad_value[i];
        (void)memset(&d, 0, sizeof d);
        prefill(&a);
        a.code = e->prop(v, u, NULL, &a.value, &a.sd, &a.note, a.grad, &d);
        bad += chk(a.code == RM_DIMENSIONAL_BAD_STD_DEV + (256 * 2), "bad std_dev code");
        bad += chk(strcmp(d.field, "std_dev") == 0, "bad std_dev name");
        bad += chk(untouched(&a), "bad std_dev writes nothing");
    }
    return bad;
}

/* A required NULL pointer is reported at its parameter position. */
static int null_pointers(const struct entry *e, const double *v, const double *u)
{
    struct result a;
    int bad = 0;
    prefill(&a);
    bad += chk(e->prop(NULL, u, NULL, &a.value, &a.sd, &a.note, a.grad, NULL) == 3 + 256, "value");
    bad += chk(e->prop(v, NULL, NULL, &a.value, &a.sd, &a.note, a.grad, NULL) == 3 + 512, "std_dev");
    bad += chk(e->prop(v, u, NULL, NULL, &a.sd, &a.note, a.grad, NULL) == 3 + 1024, "out_value");
    bad += chk(e->prop(v, u, NULL, &a.value, NULL, &a.note, a.grad, NULL) == 3 + 1280, "out_std_dev");
    bad += chk(e->prop(v, u, NULL, &a.value, &a.sd, NULL, a.grad, NULL) == 3 + 1536, "out_note");
    bad += chk(untouched(&a), "null pointers write nothing");
    call(e, v, u, NULL, &a, 0);
    bad += chk(a.code == 0, "NULL out_grad succeeds");
    return bad;
}

static int invalid(void)
{
    const struct entry *e = find("flow::mach");
    const double v[2] = {6.0, 3.0};
    const double u[2] = {0.1, 0.1};
    const double zero[2] = {6.0, 0.0};
    const double skew[4] = {1, 0.5, 0.2, 1};
    struct result a;
    double plain = 0.0;
    int expected = rm_dimensional_mach(zero[0], zero[1], &plain, NULL);
    int bad = bad_deviations(e, v);
    prefill(&a);
    bad += chk(expected != 0, "plain call fails");
    a.code = e->prop(zero, u, NULL, &a.value, &a.sd, &a.note, a.grad, NULL);
    bad += chk(a.code == expected && untouched(&a), "nominal error equals the plain call");
    a.code = e->prop(v, u, skew, &a.value, &a.sd, &a.note, a.grad, NULL);
    bad += chk(a.code == RM_DIMENSIONAL_BAD_CORRELATION + (256 * 3) && untouched(&a), "matrix");
    return bad + null_pointers(e, v, u);
}

/* The input of one thread and the result that each of its calls must give. */
struct job {
    const struct entry *e;
    double v[MAX_IN];
    double u[MAX_IN];
    struct result want;
    int bad;
};

static void *work(void *arg)
{
    struct job *j = arg;
    struct result got;
    int k;
    for (k = 0; k < 2000; k++) {
        call(j->e, j->v, j->u, NULL, &got, k % 2);
        j->bad += (got.code != 0 || !same(got.value, j->want.value) || !same(got.sd, j->want.sd) ||
                   got.note != j->want.note);
        if (k % 2 != 0) {
            j->bad += (memcmp(got.grad, j->want.grad, sizeof(double) * (size_t)j->e->n) != 0);
        }
    }
    return NULL;
}

/* Fills the job of thread i with its own inputs. */
static void make_job(struct job *j, const char *name, int i)
{
    int k;
    j->e = find(name);
    j->bad = 0;
    for (k = 0; k < MAX_IN; k++) {
        j->v[k] = 1.5 + (0.25 * (double)(i + k));
        j->u[k] = 0.01 * (double)(i + 1);
    }
    call(j->e, j->v, j->u, NULL, &j->want, 1);
}

static int threads(void)
{
    const char *const names[4] = {"flow::reynolds", "mass::schmidt", "convection::eckert",
                                  "heat::prandtl"};
    struct job jobs[4];
    pthread_t t[4];
    int bad = 0;
    int i;
    for (i = 0; i < 4; i++) {
        make_job(&jobs[i], names[i], i);
        bad += chk(jobs[i].want.code == 0, "reference call");
    }
    for (i = 0; i < 4; i++) {
        bad += chk(pthread_create(&t[i], NULL, work, &jobs[i]) == 0, "thread start");
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        bad += chk(jobs[i].bad == 0, "thread result");
    }
    return bad;
}

int main(int argc, char **argv)
{
    const char *s = (argc > 1) ? argv[1] : "";
    int bad = 2;
    if (strcmp(s, "replay") == 0 && argc > 2) {
        bad = replay(argv[2]);
    } else if (strcmp(s, "covariance") == 0) {
        bad = covariance();
    } else if (strcmp(s, "limits") == 0) {
        bad = limits();
    } else if (strcmp(s, "corners") == 0) {
        bad = corners();
    } else if (strcmp(s, "jumps") == 0) {
        bad = jumps();
    } else if (strcmp(s, "invalid") == 0) {
        bad = invalid();
    } else if (strcmp(s, "threads") == 0) {
        bad = threads();
    } else {
        (void)fprintf(stderr, "unknown scenario\n");
    }
    return bad != 0;
}
