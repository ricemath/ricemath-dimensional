/* C99 and C++ test of the optional uncertainty header. Exit 0 when all checks pass.
 * Compiled with either header order: define ORDER_OTHER_FIRST for the other order. */
#ifdef ORDER_OTHER_FIRST
#include "other_lib.h"
#include "ricemath_dimensional_uncertain.h"
#else
#include "ricemath_dimensional_uncertain.h"
#include "other_lib.h"
#endif
#include <stddef.h>
#include <string.h>

#define CHECK(c) do { if (!(c)) return __LINE__; } while (0)

int main(void)
{
    rm_measured in;
    rm_measured_out out;
    /* Frozen layouts. */
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, value) == 0
          && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(sizeof(((rm_measured_out_f32 *)0)->value) == sizeof(float));
    CHECK(sizeof(((rm_measured_out *)0)->std_dev) == sizeof(double));
    /* Existing numbers are kept; new kinds are distinct. */
    CHECK(RM_DIMENSIONAL_OK == 0 && RM_DIMENSIONAL_INVALID_INPUT == 1 && RM_DIMENSIONAL_NO_VALUE == 2);
    CHECK(RM_DIMENSIONAL_NULL_POINTER == 3 && RM_DIMENSIONAL_PANIC == 4 && RM_DIMENSIONAL_UNKNOWN_ERROR == 5);
    CHECK(RM_DIMENSIONAL_BAD_STD_DEV == 6 && RM_DIMENSIONAL_BAD_CORRELATION == 7 && RM_DIMENSIONAL_UNAVAILABLE == 8);
    /* Pass a value between libraries. */
    in.value = 2.0;
    in.std_dev = 0.5;
    out = other_scale(in, 2.0);
    CHECK(out.value == 4.0 && out.std_dev == 1.0);
    /* Note decoding. */
    CHECK(RM_DIMENSIONAL_NOTE_KIND(0) == 0 && RM_DIMENSIONAL_NOTE_INPUT(0) == -1);
    CHECK(RM_DIMENSIONAL_NOTE_KIND(out.note) == 1 && RM_DIMENSIONAL_NOTE_INPUT(out.note) == 2);
    CHECK(strcmp(rm_dimensional_note_text(0), "none") == 0);
    CHECK(strcmp(rm_dimensional_note_text(out.note), "near_limit") == 0);
    CHECK(strcmp(rm_dimensional_note_text(2 + 256), "unavailable") == 0);
    CHECK(RM_DIMENSIONAL_NOTE_INPUT(2 + 256) == 0);
    CHECK(rm_dimensional_note_text(out.note) == rm_dimensional_note_text(1));
    return 0;
}
