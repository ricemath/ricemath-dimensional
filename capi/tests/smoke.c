#include "ricemath_dimensional.h"
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static size_t checks;
static int failed;
static void check(int passed, const char *name) {
    ++checks;
    if (!passed) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define AT(type, field, offset) CHECK(offsetof(rm_dimensional_##type, field) == (offset))
typedef rm_dimensional_dimension Dim;
typedef rm_dimensional_rational Rat;
static const Dim force = {{1, 1, -2, 0, 0, 0, 0}};
static const Dim length = {{0, 1, 0, 0, 0, 0, 0}};
static const Dim speed = {{0, 1, -1, 0, 0, 0, 0}};
static const Dim density = {{1, -3, 0, 0, 0, 0, 0}};
static const Dim viscosity = {{1, -1, -1, 0, 0, 0, 0}};
static const Dim time_dim = {{0, 0, 1, 0, 0, 0, 0}};
static const Dim mass = {{1, 0, 0, 0, 0, 0, 0}};
static const Dim acceleration = {{0, 1, -2, 0, 0, 0, 0}};
static const Dim area = {{0, 2, 0, 0, 0, 0, 0}};
static const Dim zero = {{0, 0, 0, 0, 0, 0, 0}};

static void layouts(void) {
    CHECK(sizeof(Dim) == 28); AT(dimension, exponents, 0);
    CHECK(sizeof(Rat) == 16); AT(rational, num, 0); AT(rational, den, 8);
    CHECK(sizeof(((Rat *)0)->num) == 8); CHECK(sizeof(((Rat *)0)->den) == 8);
    CHECK(sizeof(rm_dimensional_echelon) == 1832);
    AT(echelon, entries, 0); AT(echelon, pivots, 1792); AT(echelon, rank, 1820); AT(echelon, variables, 1824);
    CHECK(sizeof(rm_dimensional_factor) == 40);
    AT(factor, dimension, 0); AT(factor, exponent, 28); AT(factor, name, 32);
    CHECK(sizeof(rm_dimensional_number) == 336);
    AT(number, symbol, 0); AT(number, name, 8); AT(number, function, 40); AT(number, definition, 56);
    AT(number, denominator, 88); AT(number, factor_count, 92); AT(number, factors, 96);
}
#define VALUE(name, expected, ...) ( \
    CHECK(rm_dimensional_##name(__VA_ARGS__, &out, NULL) == 0), CHECK(out == (expected)), \
    CHECK(rm_dimensional_##name##_f32(__VA_ARGS__, &out32, NULL) == 0), CHECK(out32 == (float)(expected)) \
)
static void numbers(void) {
    double out = -777;
    float out32 = -777;
    VALUE(reynolds, 4, 2, 4, 8, 16); VALUE(reynolds_kinematic, 1, 2, 4, 8);
    VALUE(mach, 2, 4, 2); VALUE(froude, 2, 4, 2, 2); VALUE(euler, 1, 8, 2, 2);
    VALUE(strouhal, 4, 2, 4, 2); VALUE(knudsen, 0.25, 1, 4); VALUE(weber, 4, 2, 4, 2, 16);
    VALUE(capillary, 0.5, 2, 4, 16); VALUE(bond, -16, -2, 8, 4, 16);
    VALUE(prandtl, 1, 4, 2, 8); VALUE(nusselt, 4, 8, 2, 4); VALUE(biot, 4, 8, 2, 4);
    VALUE(peclet, 8, 4, 2, 1); VALUE(stanton, 2, 16, 2, 4, 1); VALUE(fourier, 2, 2, 4, 2);
    VALUE(schmidt, 2, 4, 2); VALUE(sherwood, 1, 2, 4, 8); VALUE(lewis, 4, 8, 2);
    VALUE(mass_peclet, 8, 4, 2, 1); VALUE(grashof, -32, 8, 2, -4, 2, 4);
    VALUE(rayleigh, 16, 8, 2, 4, 2, 4, 8); VALUE(richardson, 8, 8, 2, 4, 2, 4);
    VALUE(eckert, -8, 4, 2, -1);
    VALUE(archimedes, 1, 1, 1, 1, 1, 1);
    VALUE(jakob, 1, 4, 2, 8); VALUE(stefan, 1, 4, 2, 8); VALUE(graetz, 4, 8, 2, 4, 2);
    VALUE(boiling, 1, 8, 2, 4); VALUE(damkohler, 4, 8, 2, 4); VALUE(thiele_modulus, 4, 2, 8, 2);
    VALUE(mass_stanton, 2, 8, 4); VALUE(mass_biot, 4, 8, 2, 4);
    VALUE(galilei, 1, 1, 1, 1);
    VALUE(morton, 1, 1, 1, 1, 1, 1);
    VALUE(ohnesorge, 1, 1, 1, 1, 1);
    VALUE(dean, 1, 1, 1, 1, 1, 1);
    VALUE(rossby, 1, 1, 1, 1);
    VALUE(ekman, 1, 1, 1, 1);
    VALUE(cauchy, 1, 1, 1, 1);
    VALUE(stokes_number, 1, 1, 1, 1);
    VALUE(hartmann, 1, 1, 1, 1, 1);
}
static void matrices(void) {
    const Dim vars[] = {force, length, speed, density, viscosity};
    const Dim re[] = {density, speed, length, viscosity};
    const Dim ns[] = {time_dim, length, mass, acceleration};
    const Dim pi[] = {area, length, time_dim};
    const int64_t powers[] = {1, 1, 1, -1};
    const int64_t expected[] = {2, -1, 0, 1};
    rm_dimensional_echelon echelon;
    Dim out;
    int64_t basis[1][16] = {{0}};
    Rat groups[1][16] = {{{0, 1}}};
    double value;
    float value32;
    const double model[] = {4, 2, 1};
    const float model32[] = {4, 2, 1};
    const size_t order[] = {1, 0, 2};
    size_t rank = 777;
    size_t count = 777;
    size_t repeating[2] = {777, 777};
    CHECK(rm_dimensional_rank(vars, 5, &rank, NULL) == 0); CHECK(rank == 3);
    CHECK(rm_dimensional_echelon_form(vars, 5, &echelon, NULL) == 0); CHECK(echelon.rank == 3);
    CHECK(rm_dimensional_product_dimension(re, 4, powers, 4, &out, NULL) == 0);
    CHECK(memcmp(&out, &zero, sizeof(out)) == 0);
    CHECK(rm_dimensional_nullspace_basis(ns, 4, basis, 1, &count, NULL) == 0); CHECK(count == 1);
    for (size_t i = 0; i < 4; ++i) { CHECK(basis[0][i] == expected[i]); }
    CHECK(rm_dimensional_default_repeating(pi, 3, repeating, 2, &count, NULL) == 0);
    CHECK(count == 2); CHECK(repeating[0] == 0); CHECK(repeating[1] == 2);
    CHECK(rm_dimensional_pi_groups(pi, 3, repeating, 2, groups, 1, &count, NULL) == 0); CHECK(count == 1);
    CHECK(groups[0][0].num == -1 && groups[0][0].den == 2);
    CHECK(groups[0][1].num == 1 && groups[0][1].den == 1);
    CHECK(groups[0][2].num == 0 && groups[0][2].den == 1);
    CHECK(rm_dimensional_pi_value(groups[0], 3, model, 3, &value, NULL) == 0); CHECK(value == 1);
    CHECK(rm_dimensional_pi_value_f32(groups[0], 3, model32, 3, &value32, NULL) == 0); CHECK(value32 == 1);
    CHECK(rm_dimensional_prototype_value(groups[0], 3, model, 3, model, 3, 1, &value, NULL) == 0); CHECK(value == 2);
    CHECK(rm_dimensional_prototype_value_f32(groups[0], 3, model32, 3, model32, 3, 1, &value32, NULL) == 0); CHECK(value32 == 2);
    CHECK(rm_dimensional_is_repeating_set(pi, 3, repeating, 2, &count, NULL) == 0); CHECK(count == 1);
    CHECK(rm_dimensional_repeating_by_preference(pi, 3, order, 3, repeating, 2, &count, NULL) == 0);
    CHECK(count == 2 && repeating[0] == 1 && repeating[1] == 2);
}
#define FRACTION(call, n, d) do { CHECK((call) == 0); CHECK(out.num == (n) && out.den == (d)); } while (0)
static void arithmetic(void) {
    const Rat a = {1, 2};
    const Rat b = {-2, 3};
    Rat out;
    Dim dim;
    CHECK(rm_dimensional_dimension_product(&length, &time_dim, &dim, NULL) == 0);
    CHECK(dim.exponents[1] == 1 && dim.exponents[2] == 1);
    CHECK(rm_dimensional_dimension_quotient(&length, &time_dim, &dim, NULL) == 0);
    CHECK(memcmp(&dim, &speed, sizeof(dim)) == 0);
    CHECK(rm_dimensional_dimension_power(&length, 2, &dim, NULL) == 0);
    CHECK(memcmp(&dim, &area, sizeof(dim)) == 0);
    FRACTION(rm_dimensional_rational_new(2, -4, &out, NULL), -1, 2);
    FRACTION(rm_dimensional_rational_checked_add(&a, &b, &out, NULL), -1, 6);
    FRACTION(rm_dimensional_rational_checked_sub(&a, &b, &out, NULL), 7, 6);
    FRACTION(rm_dimensional_rational_checked_mul(&a, &b, &out, NULL), -1, 3);
    FRACTION(rm_dimensional_rational_checked_div(&a, &b, &out, NULL), -3, 4);
    FRACTION(rm_dimensional_rational_checked_neg(&b, &out, NULL), 2, 3);
}
static void text_and_catalog(void) {
    char buf[RM_DIMENSIONAL_TEXT_SIZE];
    size_t len = 777;
    Dim out;
    rm_dimensional_number number;
    CHECK(rm_dimensional_format_dimension(&area, buf, sizeof(buf), &len, NULL) == 0);
    CHECK(len == 3 && strcmp(buf, "L^2") == 0);
    CHECK(rm_dimensional_parse_dimension(buf, len, &out, NULL) == 0);
    CHECK(memcmp(&out, &area, sizeof(out)) == 0);
    CHECK(rm_dimensional_catalog_len() >= 23);
    CHECK(rm_dimensional_catalog(0, &number, NULL) == 0); CHECK(number.symbol[0] != '\0');
    CHECK(rm_dimensional_find("Re", 2, &number, NULL) == 0);
    CHECK(strcmp(number.function, "reynolds") == 0); CHECK(number.factor_count == 4);
}
static void errors(void) {
    double out = -777;
    float out32 = -777;
    Dim vars[17] = {{{0}}};
    size_t rank = 777;
    size_t len = 777;
    char buf[3] = {'x', 'x', 'x'};
    const char marker[3] = {'x', 'x', 'x'};
    Rat rat = {777, 1};
    rm_dimensional_number number;
    rm_dimensional_number saved;
    memset(&number, 77, sizeof(number)); memcpy(&saved, &number, sizeof(saved));
    CHECK(rm_dimensional_reynolds(1, 1, 1, 0, &out, NULL) == 1025); CHECK(out == -777);
    CHECK(rm_dimensional_reynolds_f32(1, 1, 1, 0, &out32, NULL) == 1025); CHECK(out32 == -777);
    CHECK(rm_dimensional_reynolds(DBL_MAX, DBL_MAX, 1, 1, &out, NULL) == 2); CHECK(out == -777);
    CHECK(rm_dimensional_reynolds_f32(FLT_MAX, FLT_MAX, 1, 1, &out32, NULL) == 2); CHECK(out32 == -777);
    CHECK(rm_dimensional_reynolds(1, 1, 1, 1, NULL, NULL) == 1283);
    CHECK(rm_dimensional_reynolds_f32(1, 1, 1, 1, NULL, NULL) == 1283);
    CHECK(rm_dimensional_rank(vars, 17, &rank, NULL) == 257); CHECK(rank == 777);
    CHECK(rm_dimensional_format_dimension(&area, buf, sizeof(buf), &len, NULL) == 513);
    CHECK(memcmp(buf, marker, sizeof(buf)) == 0); CHECK(len == 777);
    CHECK(rm_dimensional_rational_new(1, 0, &rat, NULL) == 513); CHECK(rat.num == 777 && rat.den == 1);
    CHECK(rm_dimensional_find("re", 2, &number, NULL) == 257); CHECK(memcmp(&number, &saved, sizeof(number)) == 0);
    CHECK(rm_dimensional_catalog(rm_dimensional_catalog_len(), &number, NULL) == 257);
    CHECK(memcmp(&number, &saved, sizeof(number)) == 0);
}
static void details(void) {
    rm_dimensional_error_detail detail;
    const rm_dimensional_error_detail clear = {0};
    double out = -777;
    rm_dimensional_number number;
    char buf[3];
    size_t len = 777;
    const Rat a = {1, 1};
    const Rat b = {0, 1};
    const Rat invalid = {1, 0};
    Rat rat = {777, 1};
    CHECK(sizeof(detail) == 208);
    AT(error_detail, code, 0); AT(error_detail, set, 4); AT(error_detail, expected, 8);
    AT(error_detail, found, 16); AT(error_detail, index, 24); AT(error_detail, expected_value, 32);
    AT(error_detail, found_value, 40); AT(error_detail, field, 48); AT(error_detail, reason, 80);
    memset(&detail, 'x', sizeof(detail));
    CHECK(rm_dimensional_reynolds(1, 1, 1, 0, &out, &detail) == 1025);
    CHECK(detail.code == 1025 && strcmp(detail.field, "mu") == 0 && detail.reason[0] != '\0' && detail.set == 0);
    CHECK(rm_dimensional_reynolds(1, 1, 1, 0, &out, NULL) == 1025);
    CHECK(rm_dimensional_catalog(rm_dimensional_catalog_len(), &number, &detail) == 257);
    CHECK(detail.code == 257 && strcmp(detail.field, "index") == 0);
    CHECK(strcmp(detail.reason, "the index is not less than the catalog length") == 0);
    CHECK(rm_dimensional_catalog(rm_dimensional_catalog_len(), &number, NULL) == 257);
    CHECK(rm_dimensional_format_dimension(&area, buf, sizeof(buf), &len, &detail) == 513);
    CHECK(detail.code == 513 && strcmp(detail.field, "buf") == 0 && strcmp(detail.reason, "is too short for the text") == 0);
    CHECK(rm_dimensional_format_dimension(&area, buf, sizeof(buf), &len, NULL) == 513);
    CHECK(rm_dimensional_rational_checked_div(&a, &b, &rat, &detail) == 513);
    CHECK(detail.code == 513 && strcmp(detail.field, "divisor") == 0);
    CHECK(rm_dimensional_rational_checked_div(&a, &b, &rat, NULL) == 513);
    CHECK(rm_dimensional_rational_checked_neg(&invalid, &rat, &detail) == 257);
    CHECK(detail.code == 257 && strcmp(detail.field, "divisor") == 0);
    CHECK(rm_dimensional_rational_checked_neg(&invalid, &rat, NULL) == 257);
    CHECK(rm_dimensional_reynolds(1, 1, 1, 1, &out, &detail) == 0);
    CHECK(memcmp((const unsigned char *)&detail, (const unsigned char *)&clear, sizeof(detail)) == 0);
}
static void metadata(void) {
    const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    CHECK(rm_dimensional_error_kind(1 + 256 * 3) == 1);
    for (size_t i = 0; i < 6; ++i) { CHECK(strcmp(rm_dimensional_error_kind_name((int32_t)i), names[i]) == 0); }
    CHECK(strcmp(rm_dimensional_error_kind_name(769), "invalid_input") == 0);
    CHECK(strcmp(rm_dimensional_error_kind_name(99), "unknown") == 0);
    CHECK(rm_dimensional_version()[0] != '\0');
}
/* Given double columns, each batch preserves scalar bits and its first error. */
#define BATCH_TEST(name, params, scalar_params) \
static void batch_##name(size_t n) { \
    double a[65]; \
    double b[65]; \
    double c[65]; \
    double d[65]; \
    double out[65]; \
    size_t index = 99; \
    for (size_t i = 0; i < 65; ++i) { a[i] = (double)i + 0.5; b[i] = 2; c[i] = 4; d[i] = 8; } \
    (void)c; (void)d; \
    CHECK(rm_dimensional_##name##_batch params == 0); \
    CHECK(index == SIZE_MAX); \
    for (size_t i = 0; i < n; ++i) { \
        double expected = 0; \
        CHECK(rm_dimensional_##name scalar_params == 0); \
        CHECK(memcmp((const unsigned char *)&out[i], (const unsigned char *)&expected, sizeof(double)) == 0); \
    } \
    if (n > 1) { \
        a[1] = -1; \
        CHECK(rm_dimensional_##name##_batch params == 257); \
        CHECK(index == 1); CHECK(isnan(out[1])); \
        CHECK(!isnan(out[0])); \
    } \
}
BATCH_TEST(reynolds, (a,n,b,n,c,n,d,n,out,n,&index,NULL), (a[i],b[i],c[i],d[i],&expected,NULL))
BATCH_TEST(mach, (a,n,b,n,out,n,&index,NULL), (a[i],b[i],&expected,NULL))
BATCH_TEST(prandtl, (a,n,b,n,c,n,out,n,&index,NULL), (a[i],b[i],c[i],&expected,NULL))
BATCH_TEST(nusselt, (a,n,b,n,c,n,out,n,&index,NULL), (a[i],b[i],c[i],&expected,NULL))
static void batches(void) {
    const size_t lengths[] = {0, 1, 64, 65};
    for (size_t i = 0; i < 4; ++i) {
        batch_reynolds(lengths[i]); batch_mach(lengths[i]);
        batch_prandtl(lengths[i]); batch_nusselt(lengths[i]);
    }
}
int main(void) {
    layouts(); numbers(); matrices(); arithmetic(); text_and_catalog(); errors(); metadata();
    details(); batches();
    printf("%zu checks\n", checks);
    return failed;
}
