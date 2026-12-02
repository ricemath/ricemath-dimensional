#include "ricemath_dimensional.h"
#include <stdio.h>
#include <inttypes.h>

int main(void) {
    const rm_dimensional_dimension vars[] = {{{0, 2, 0, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{0, 0, 1, 0, 0, 0, 0}}};
    const rm_dimensional_dimension ns[] = {{{0, 0, 1, 0, 0, 0, 0}}, {{0, 1, 0, 0, 0, 0, 0}}, {{1, 0, 0, 0, 0, 0, 0}}, {{0, 1, -2, 0, 0, 0, 0}}};
    const rm_dimensional_dimension pressure = {{1, -1, -2, 0, 0, 0, 0}};
    double re = 0;
    float re32 = 0;
    size_t rank = 0;
    size_t repeating[2] = {0};
    size_t count = 0;
    size_t len = 0;
    rm_dimensional_rational groups[1][16] = {{{0, 1}}};
    int64_t basis[1][16] = {{0}};
    char text[RM_DIMENSIONAL_TEXT_SIZE] = {0};
    rm_dimensional_number number = {0};
    rm_dimensional_error_detail d;
    int32_t code;
    /* Test numbers in coherent units, not material property data. */
    if (rm_dimensional_reynolds(998.2, 1.5, 0.05, 0.001002, &re, NULL) != 0 ||
        rm_dimensional_reynolds_f32(998.2f, 1.5f, 0.05f, 0.001002f, &re32, NULL) != 0 ||
        rm_dimensional_rank(vars, 3, &rank, NULL) != 0 ||
        rm_dimensional_default_repeating(vars, 3, repeating, 2, &count, NULL) != 0 ||
        rm_dimensional_pi_groups(vars, 3, repeating, count, groups, 1, &count, NULL) != 0 ||
        rm_dimensional_nullspace_basis(ns, 4, basis, 1, &count, NULL) != 0 ||
        rm_dimensional_format_dimension(&pressure, text, sizeof(text), &len, NULL) != 0 ||
        rm_dimensional_find("Re", 2, &number, NULL) != 0) { return 1; }
    printf("Re: %.15g\n", re);
    printf("Re f32: %.6g\n", (double)re32);
    printf("rank: %zu\n", rank);
    printf("repeating: %zu %zu\n", repeating[0], repeating[1]);
    printf("pi: %" PRId64 "/%" PRId64 " %" PRId64 "/%" PRId64 " %" PRId64 "/%" PRId64 "\n", groups[0][0].num, groups[0][0].den, groups[0][1].num, groups[0][1].den, groups[0][2].num, groups[0][2].den);
    printf("nullspace: %" PRId64 " %" PRId64 " %" PRId64 " %" PRId64 "\n", basis[0][0], basis[0][1], basis[0][2], basis[0][3]);
    printf("pressure: %s\n", text);
    printf("catalog: %s; %s; %s\n", number.name, number.function, number.definition);
    code = rm_dimensional_reynolds(998.2, 1.5, 0.05, 0, &re, &d);
    printf("error: %" PRId32 "; kind %" PRId32 "; %s; position %" PRId32 "; field %s\n", code, rm_dimensional_error_kind(code), rm_dimensional_error_kind_name(code), code / 256 - 1, d.field);
    return 0;
}
