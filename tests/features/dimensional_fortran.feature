Feature: Dimensional Fortran measured generics
  Each scenario is proved by a Rust test in tests/dimensional_fortran.rs, which compiles
  tests/fortran/measured_checks.f90 and a driver made from the reference rows.

  Scenario: Plain Fortran procedures remain compatible
    Given the plain module ricemath_dimensional and a plain call
    When the same generic name is called with measured arguments
    Then the plain procedures are unchanged and the nominal bits are equal

  Scenario: Fortran propagation matches the reference
    Given tests/data/uncertain_reference.tsv and measured inputs in plain order
    When the generics run with the correlation supplied and omitted
    Then nominal bits, deviations and gradients agree with the reference

  Scenario: Fortran reports invalid inputs
    Given negative, infinite or NaN deviations and out-of-range nominal inputs
    When a measured generic runs
    Then std_dev is reported for deviations and the plain reason for nominal inputs

  Scenario: Fortran displays input limit warnings
    Given a valid input whose two-deviation interval leaves its range
    When the generic runs and note_text renders the note
    Then it succeeds with near_limit naming the input

  Scenario: Fortran preserves corner gradients
    Given correlated inputs near seams
    When the generic runs
    Then the largest deviation and the winning gradient are returned

  Scenario: Fortran preserves jump reasons
    Given a seam with s greater than 0.01 u
    When the generic runs
    Then the call fails with the unavailable status and writes no result

  Scenario: Fortran documentation introduces measured calls separately
    Given the Fortran user page fortran/README.md
    When checked against the page standards
    Then the plain example comes first and a later section compares both calls

  Scenario: Fortran passes repository checks
    Given the Fortran change
    When the importer tests and tools/gate.sh run offline
    Then they pass
