/* One wrapper for each float function of the C header: double and float forms. */
#include "wrap.h"
#include "ricemath_dimensional_uncertain.h"

#define A(i) REAL(x)[i]
#define F(i) (float)REAL(x)[i]
#define ARGS2(G) G(0), G(1)
#define ARGS3(G) G(0), G(1), G(2)
#define ARGS4(G) G(0), G(1), G(2), G(3)
#define ARGS5(G) G(0), G(1), G(2), G(3), G(4)
#define ARGS6(G) G(0), G(1), G(2), G(3), G(4), G(5)

static SEXP propagated(double y, double s, int32_t note, const double *g, int n)
{
    const char *names[] = {"value", "std_dev", "note", "grad", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, ScalarReal(y));
    SET_VECTOR_ELT(out, 1, ScalarReal(s));
    SET_VECTOR_ELT(out, 2, ScalarInteger(note));
    SEXP grad = allocVector(REALSXP, n);
    SET_VECTOR_ELT(out, 3, grad);
    for (int i = 0; i < n; i++)
        REAL(grad)[i] = g[i];
    UNPROTECT(1);
    return out;
}

#define FN(name, n)                                                        \
    SEXP r_##name(SEXP x, SEXP single)                                     \
    {                                                                      \
        rm_dimensional_error_detail d;                                     \
        double y = 0;                                                      \
        float z = 0;                                                       \
        int32_t code;                                                      \
        if (asLogical(single) == 1) {                                      \
            code = rm_dimensional_##name##_f32(ARGS##n(F), &z, &d);        \
            y = z;                                                         \
        } else {                                                           \
            code = rm_dimensional_##name(ARGS##n(A), &y, &d);              \
        }                                                                  \
        return r_result(code, &d, ScalarReal(y));                          \
    }
#include "floats.h"
#undef FN

/* The _propagate twins: list(value, std_dev, note, grad) from the nominal values, the
 * deviations and an optional row-major correlation matrix (empty means independent). */
#define FN(name, n)                                                        \
    SEXP r_##name##_propagate(SEXP x, SEXP sd, SEXP corr)                  \
    {                                                                      \
        rm_dimensional_error_detail d;                                     \
        double y = 0, s = 0, g[n];                                         \
        int32_t note = 0;                                                  \
        const double *c = XLENGTH(corr) > 0 ? REAL(corr) : NULL;           \
        int32_t code = rm_dimensional_##name##_propagate(                  \
            REAL(x), REAL(sd), c, &y, &s, &note, g, &d);                   \
        return r_result(code, &d, propagated(y, s, note, g, n));           \
    }
#include "floats.h"
#undef FN
