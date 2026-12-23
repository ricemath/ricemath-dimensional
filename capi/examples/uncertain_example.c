/* The example of "Numbers with an uncertainty" in docs/c-api.md. C99. */
#include <stdio.h>
#include "ricemath_dimensional_uncertain.h"

int main(void)
{
    rm_dimensional_error_detail detail;
    double plain = 0.0;
    rm_measured_out out = {0.0, 0.0, 0};
    int32_t code;

    /* The plain call: a number only. */
    code = rm_dimensional_schmidt(1.0, 3.0, &plain, &detail);
    printf("plain: code %d value %.6f\n", (int)code, plain);

    /* The measured call: the same inputs with a standard deviation each. */
    {
        rm_measured nu = {1.0, 0.6};
        rm_measured d = {3.0, 0.0};
        code = rm_dimensional_schmidt_u(nu, d, &out, &detail);
    }
    printf("measured: code %d value %.6f std_dev %.6f\n", (int)code, out.value, out.std_dev);
    /* Always read note: zero means no report; a nonzero note is not an error. */
    printf("note: %s, input %d\n", rm_dimensional_note_text(out.note),
           (int)RM_DIMENSIONAL_NOTE_INPUT(out.note));

    /* The lower-level form: arrays, an optional correlation matrix and the gradient. */
    {
        const double value[2] = {1.0, 3.0};
        const double std_dev[2] = {0.6, 0.0};
        double result = 0.0;
        double deviation = 0.0;
        double gradient[2] = {0.0, 0.0};
        int32_t note = 0;
        code = rm_dimensional_schmidt_propagate(value, std_dev, NULL, &result, &deviation, &note,
                                                gradient, &detail);
        printf("propagate: code %d value %.6f std_dev %.6f gradient %.6f %.6f note %s\n",
               (int)code, result, deviation, gradient[0], gradient[1],
               rm_dimensional_note_text(note));
    }
    return 0;
}
