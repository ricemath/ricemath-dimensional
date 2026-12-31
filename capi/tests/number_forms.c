#include "ricemath_dimensional.h"
#include <assert.h>
#include <float.h>
#include <stddef.h>
#include <stdint.h>

static void test_single_precision(void) {
    float single = 0.0f;
    rm_dimensional_error_detail detail;
    assert(rm_dimensional_mach_f32(170.0f, 340.0f, &single, &detail) == 0);
    assert(single == 0.5f);
    assert(rm_dimensional_mach_f32(FLT_MAX, 0.5f, &single, &detail) != 0);
    assert(single == 0.5f);
}

static void test_exact_ratios(void) {
    rm_ratio ratio = {0, 1};
    rm_dimensional_error_detail detail;
    const rm_ratio one = {1, 1};
    const rm_ratio three = {3, 1};
    const rm_ratio zero_den = {1, 0};
    const int64_t wide = INT64_C(9007199254740993);
    assert(sizeof(rm_ratio) == 2 * sizeof(int64_t));
    assert(offsetof(rm_ratio, den) == sizeof(int64_t));
    assert(rm_dimensional_mach_ratio(one, three, &ratio, &detail) == 0);
    assert(ratio.num == 1 && ratio.den == 3);
    assert(rm_dimensional_mach_i64(170, 340, &ratio, &detail) == 0);
    assert(ratio.num == 1 && ratio.den == 2);
    assert(rm_dimensional_mach_i64(wide, 1, &ratio, &detail) == 0);
    assert(ratio.num == wide && ratio.den == 1);
    assert(rm_dimensional_mach_ratio(one, zero_den, &ratio, &detail) != 0);
    assert(ratio.num == wide && ratio.den == 1);
}

static void test_rounded_ratios(void) {
    double rounded = 0.0;
    rm_dimensional_error_detail detail;
    const int64_t wide = INT64_C(9007199254740993);
    assert(rm_dimensional_froude_i64(3, 2, 8, &rounded, &detail) == 0);
    assert(rounded == 0.75);
    assert(rm_dimensional_froude_i64(wide, 2, 8, &rounded, &detail) != 0);
    assert(rounded == 0.75);
}

int main(void) {
    test_single_precision();
    test_exact_ratios();
    test_rounded_ratios();
    return 0;
}
