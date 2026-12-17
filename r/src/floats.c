/* One wrapper for each float function of the C header: double and float forms. */
#include "wrap.h"

#define A(i) REAL(x)[i]
#define F(i) (float)REAL(x)[i]
#define ARGS2(G) G(0), G(1)
#define ARGS3(G) G(0), G(1), G(2)
#define ARGS4(G) G(0), G(1), G(2), G(3)
#define ARGS5(G) G(0), G(1), G(2), G(3), G(4)
#define ARGS6(G) G(0), G(1), G(2), G(3), G(4), G(5)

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
