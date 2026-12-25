# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

Dimensional analysis for COBOL (GnuCOBOL, free format). A program calls the C library
`ricemath_dimensional` with `CALL`. The copybooks of `cobol/copy` give the status codes and the
record layouts.

## Example

Reynolds number of a flow with density 1.25, speed 1.625, length 2.0 and viscosity 2.375:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. PLAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
01 OUT-D                COMP-2.
01 STATUS-CODE          BINARY-LONG.
PROCEDURE DIVISION.
    CALL "rm_dimensional_reynolds" USING BY VALUE 1.25 BY VALUE 1.625
        BY VALUE 2.0 BY VALUE 2.375 BY REFERENCE OUT-D
        BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "status " STATUS-CODE " reynolds " OUT-D
    STOP RUN.
```

The status is 0 on success. Any other value is a kind plus 256 times the position of the
argument; `RM-DETAIL` holds the reason.

## Functions with arrays

Four C functions take arrays: `rm_dimensional_pi_value`, `rm_dimensional_prototype_value`,
`rm_dimensional_product_dimension` and `rm_dimensional_repeating_by_preference`. Pass each table
BY REFERENCE and each length BY VALUE as an unsigned 64-bit item (`BINARY-DOUBLE UNSIGNED`). A group
power is a `BINARY-DOUBLE` numerator and denominator pair (`RMRATIONAL.cpy`); a variable is seven
`BINARY-LONG` exponents (`RMDIM.cpy`). The result is a status code. A bad input gives a status, never
a stop: `RM-D-FIELD` of `RMDETAIL.cpy` names the argument. The functions have no unit; the group is
dimensionless. `pi_value` fails with `NoValue` when the result overflows. COBOL offers the `f32`
forms only through a call by a name that the compiler links at build time: see `cobol/tests/replay.cob`.

`cobol/examples/pigroup.cob` writes the Reynolds group as the halves 2 2 2 -2 and prints:

```text
status +0000000000 pi 74715.56886227545
status +0000000769 field values
```

The tests `cobol/tests/arrays.cob` replay `tests/data/similarity.tsv`, `tests/data/repeating.tsv` and
`tests/fixtures/exact.tsv` for the four functions. They are part of `tools/gate.sh`, with
`cobol/tests/run.sh`. The scripts need `cobc` 3.2 or later.

## Measured inputs

A measured call takes a value and a standard deviation for each input, in the order of the
plain call. Include `RMUNC.cpy` in `WORKING-STORAGE` and `RMUNCALL.cpy` at the end of the
procedure division. The copybook `RMUNCALL.cpy` has one `-U` paragraph for each named number,
for example `REYNOLDS-U` and `SCHMIDT-U`. The paragraph passes the arrays `UNC-VALUES` and
`UNC-SDS` by reference to the C function `rm_dimensional_<name>_propagate`.

| Plain call | Measured call |
| --- | --- |
| `CALL "rm_dimensional_schmidt"` with values by value | `PERFORM SCHMIDT-U` with `UNC-VALUE(i)` and `UNC-SD(i)` set |
| result in `OUT-D` | `UNC-OUT-VALUE` (same bits), `UNC-OUT-SD`, `UNC-GRAD(i)`, `UNC-NOTE` |
| status in `RETURNING` | status in `UNC-STATUS` |

An exact input has deviation 0. Set `UNC-USE-CORR` to 1 and fill `UNC-CORR` (n by n, row-major)
for correlated inputs; with 0 the inputs are independent. A negative, infinite or NaN deviation
gives kind 6 and `RM-D-FIELD` is `std_dev`. A plain error keeps its plain code.

### Reading a note

After a successful call, `PERFORM NOTE-TEXT-U` writes the note to `UNC-TEXT`: `none`, or
`near_limit: ` and the name of the input whose two-standard-deviation interval leaves its range.
The value and the standard deviation are still valid. `UNC-NOTE-KIND` and `UNC-NOTE-INPUT`
hold the kind and the one-based input position. When a result jumps within the interval the call
fails with kind 8 and writes nothing. See `cobol/examples/notes.cob`.

The plain calls do not change: plain calls do not change their names, types, errors or results,
and a program that does not include the two copybooks needs nothing new.
