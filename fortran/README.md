# Dimensional numbers in Fortran

The Fortran module `ricemath_dimensional` calls the C library of this repository. Every named
number has one generic name, for example `reynolds`. A call returns the status code; 0 is
success. The result goes to the last argument before the optional error detail.

## Example

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional
  implicit none
  real(c_double) :: re
  integer(c_int32_t) :: status
  status = reynolds(1000.0_c_double, 2.0_c_double, 0.1_c_double, 0.001_c_double, re)
  if (status == rm_ok) print *, 'Reynolds number:', re
end program example
```

Build the C library of `capi/`, then link your program with the module sources in `fortran/src/`
and the library.

## Measured inputs

Use the module `ricemath_dimensional_measured` when an input has a standard deviation. It
re-exports the plain module, and each generic name takes `measured(value, std_dev)` arguments
in the plain order. An exact input has `std_dev` 0. The result is a `measured_result` with
`value`, `std_dev`, `gradient` (one entry for each input, in plain order) and `note`. The
optional matrix `corr` is the n by n correlation of the inputs; without it the inputs are
independent.

The plain call and the measured call side by side:

```fortran
program measured_example
  use, intrinsic :: iso_c_binding
  use ricemath_dimensional_measured
  implicit none
  real(c_double) :: re
  type(measured_result) :: result
  integer(c_int32_t) :: status
  status = reynolds(1000.0_c_double, 2.0_c_double, 0.1_c_double, 0.001_c_double, re)
  status = reynolds(measured(1000.0_c_double, 1.0_c_double), measured(2.0_c_double, 0.02_c_double), &
                    measured(0.1_c_double, 0.001_c_double), measured(0.001_c_double, 0.00001_c_double), &
                    result)
  if (status == rm_ok) then
    print *, result%value, result%std_dev, result%gradient
    print *, note_text(result%note)
  end if
end program measured_example
```

`result%value` has the same bits as `re`. The function `note_text(result%note)` gives `none`, or
`near_limit: ` and the name of the input whose interval of two standard deviations reaches the
edge of its range. A note is not an error: the result is complete. A negative or non-finite
`std_dev` gives status 6 and the detail field `std_dev`. A seam where the uncertainty cannot be
given linearly gives status 8, and `result` stays unchanged. A matrix of the wrong shape gives
status 7.

The plain calls do not change: their arguments, types, results and errors are the same as
before, and a program that uses only `ricemath_dimensional` needs nothing new.

## Tests

`fortran/test/replay.f90` replays `reynolds`, `reynolds_kinematic` and `mach` rows of
`tests/fixtures/values.tsv` and one bad input. `tools/gate.sh` builds the C library and runs
`fpm test --profile release` with `RICEMATH_FIXTURES` set to the fixture folder. A missing `fpm` or
`gfortran` stops the gate. The four array functions (`pi_value`, `prototype_value`,
`product_dimension`, `repeating_by_preference`) are already in the module.
