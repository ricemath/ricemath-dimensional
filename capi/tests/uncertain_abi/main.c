/* C99 and C++ test of the optional uncertainty header. Exit 0 when all checks pass,
 * else the number of failed checks. Define ORDER_OTHER_FIRST for the other header order. */
#ifdef ORDER_OTHER_FIRST
#include "other_lib.h"
#include "ricemath_dimensional_uncertain.h"
#else
#include "ricemath_dimensional_uncertain.h"
#include "other_lib.h"
#endif
#include <stddef.h>
#include <string.h>

/* 1 when the two numbers differ. */
static int ne(long long a, long long b)
{
    return a != b;
}

/* 1 when the two texts differ. */
static int nes(const char *a, const char *b)
{
    return strcmp(a, b) != 0;
}

static int check_layouts(void)
{
    int bad = 0;
    bad += ne((long long)sizeof(rm_measured), 16);
    bad += ne((long long)offsetof(rm_measured, std_dev), 8);
    bad += ne((long long)sizeof(rm_measured_out), 24);
    bad += ne((long long)offsetof(rm_measured_out, std_dev), 8);
    bad += ne((long long)offsetof(rm_measured_out, note), 16);
    bad += ne((long long)sizeof(rm_measured_f32), 8);
    bad += ne((long long)offsetof(rm_measured_f32, std_dev), 4);
    bad += ne((long long)sizeof(rm_measured_out_f32), 12);
    bad += ne((long long)offsetof(rm_measured_out_f32, note), 8);
    bad += ne((long long)sizeof(((rm_measured_out_f32 *)0)->value), (long long)sizeof(float));
    bad += ne((long long)sizeof(((rm_measured_out *)0)->std_dev), (long long)sizeof(double));
    return bad;
}

static int check_numbers(void)
{
    int bad = 0;
    bad += ne(RM_DIMENSIONAL_OK, 0);
    bad += ne(RM_DIMENSIONAL_INVALID_INPUT, 1);
    bad += ne(RM_DIMENSIONAL_NO_VALUE, 2);
    bad += ne(RM_DIMENSIONAL_NULL_POINTER, 3);
    bad += ne(RM_DIMENSIONAL_PANIC, 4);
    bad += ne(RM_DIMENSIONAL_UNKNOWN_ERROR, 5);
    bad += ne(RM_DIMENSIONAL_BAD_STD_DEV, 6);
    bad += ne(RM_DIMENSIONAL_BAD_CORRELATION, 7);
    bad += ne(RM_DIMENSIONAL_UNAVAILABLE, 8);
    return bad;
}

static int check_notes(void)
{
    rm_measured in;
    rm_measured_out out;
    int bad = 0;
    in.value = 2.0;
    in.std_dev = 0.5;
    out = other_scale(in, 2.0);
    bad += ne((long long)out.value, 4);
    bad += ne((long long)(out.std_dev * 10.0), 10);
    bad += ne(RM_DIMENSIONAL_NOTE_KIND(0), 0);
    bad += ne(RM_DIMENSIONAL_NOTE_INPUT(0), -1);
    bad += ne(RM_DIMENSIONAL_NOTE_KIND(out.note), 1);
    bad += ne(RM_DIMENSIONAL_NOTE_INPUT(out.note), 2);
    bad += ne(RM_DIMENSIONAL_NOTE_INPUT(2 + 256), 0);
    bad += nes(rm_dimensional_note_text(0), "none");
    bad += nes(rm_dimensional_note_text(out.note), "near_limit");
    bad += nes(rm_dimensional_note_text(2 + 256), "unavailable");
    bad += ne(rm_dimensional_note_text(out.note) != rm_dimensional_note_text(1), 0);
    return bad;
}

int main(void)
{
    return check_layouts() + check_numbers() + check_notes();
}
