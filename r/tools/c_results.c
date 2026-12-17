/* Prints results of the C library for the functions that no fixture file covers. */
#include <stdio.h>
#include "ricemath_dimensional.h"

static void dim(const char *name, const rm_dimensional_dimension *d)
{
    printf("%s\t%d,%d,%d,%d,%d,%d,%d\n", name, (int)d->exponents[0], (int)d->exponents[1],
        (int)d->exponents[2], (int)d->exponents[3], (int)d->exponents[4], (int)d->exponents[5],
        (int)d->exponents[6]);
}

static void rat(rm_dimensional_rational r)
{
    if (r.den == 1)
        printf("%lld", (long long)r.num);
    else
        printf("%lld/%lld", (long long)r.num, (long long)r.den);
}

static void frac(const char *name, rm_dimensional_rational r)
{
    printf("%s\t", name);
    rat(r);
    printf("\n");
}

int main(void)
{
    rm_dimensional_dimension a = {{1, -1, -2, 0, 0, 0, 0}}, b = {{0, 1, -1, 0, 0, 0, 0}}, d;
    rm_dimensional_rational x = {3, 4}, y = {-5, 6}, q;
    rm_dimensional_dimension vars[3] = {{{1, -3, 0, 0, 0, 0, 0}}, {{0, 1, -1, 0, 0, 0, 0}},
        {{1, -1, -2, 0, 0, 0, 0}}};
    rm_dimensional_echelon e;
    int i, j;

    if (rm_dimensional_dimension_product(&a, &b, &d, 0)) return 1;
    dim("dimension_product", &d);
    if (rm_dimensional_dimension_quotient(&a, &b, &d, 0)) return 1;
    dim("dimension_quotient", &d);
    if (rm_dimensional_dimension_power(&a, -3, &d, 0)) return 1;
    dim("dimension_power", &d);
    if (rm_dimensional_rational_new(10, -4, &q, 0)) return 1;
    frac("rational", q);
    if (rm_dimensional_rational_checked_add(&x, &y, &q, 0)) return 1;
    frac("rational_add", q);
    if (rm_dimensional_rational_checked_sub(&x, &y, &q, 0)) return 1;
    frac("rational_sub", q);
    if (rm_dimensional_rational_checked_mul(&x, &y, &q, 0)) return 1;
    frac("rational_mul", q);
    if (rm_dimensional_rational_checked_div(&x, &y, &q, 0)) return 1;
    frac("rational_div", q);
    if (rm_dimensional_rational_checked_neg(&x, &q, 0)) return 1;
    frac("rational_neg", q);
    if (rm_dimensional_echelon_form(vars, 3, &e, 0)) return 1;
    printf("echelon_entries\t");
    for (j = 0; j < e.variables; j++)
        for (i = 0; i < RM_DIMENSIONAL_BASE_COUNT; i++) {
            if (i || j) printf(",");
            rat(e.entries[i][j]);
        }
    printf("\nechelon_pivots\t");
    for (i = 0; i < e.rank; i++)
        printf("%s%d", i ? "," : "", (int)e.pivots[i] + 1);
    printf("\nechelon_rank\t%d\n", (int)e.rank);
    printf("catalog_len\t%d\n", (int)rm_dimensional_catalog_len());
    printf("library_version\t%s\n", rm_dimensional_version());
    return 0;
}
