# C library

The C99 interface uses caller-owned output pointers and stateless error details.
See [the C API page](../docs/c-api.md) for building, linking and the function reference.

## Number types

The plain call uses `double`. The `_f32` call takes `float` inputs and writes a `float`.
For example, `rm_dimensional_mach_f32(170.0f, 340.0f, &single, NULL)` writes `0.5f`.

The `_ratio` call takes `rm_ratio { int64_t num; int64_t den; }` inputs by value.
For example, `rm_dimensional_mach_ratio((rm_ratio){1, 1}, (rm_ratio){3, 1}, &ratio, NULL)`
writes `{1, 3}`. A zero denominator is an error. Negative denominators are accepted.
Exact outputs are reduced, with a positive denominator. A numerator or denominator outside
`int64_t` is an error; the output stays unchanged.

The `_i64` call takes `int64_t` inputs and has the same output type as `_ratio`.
For example, `rm_dimensional_mach_i64(170, 340, &ratio, NULL)` writes `{1, 2}`.
This form is necessary because C converts an `int64_t` to `double` without a message,
even above 2^53. An `int32_t` converts to `_i64` without loss.

Square-root definitions (`froude`, `ohnesorge`, `dean`, `hartmann`, `thiele_modulus`)
have rounded ratio and integer forms that write `double`. For example,
`rm_dimensional_froude_i64(3, 2, 8, &value, NULL)` writes `0.75`.
They reject integers that `double` cannot represent exactly, including 2^53 + 1.
Noninteger ratios round once per input.

`knudsen` has no ratio or integer form because the shared index does not declare one.
`pi_value` and `prototype_value` keep their existing allocation-free array forms in `double`
and `float`; the shared index declares no ratio or integer form for them.
Catalog, dimension, matrix, notation and repeating-set operations have no real scalar
number forms. Measured inputs keep the existing `_u` and `_f32_u` forms.
