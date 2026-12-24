# COBOL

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
