Feature: Dimensional Ada measured overloads
  Each scenario is proved by a Rust test in tests/dimensional_ada.rs or by the
  Ada programs in ada/tests (measured_tests.adb and literal_calls.adb).

  Scenario: Plain Ada calls remain compatible
    Given the original Ada examples and a program calling plain functions with literals
    When compiled and run without qualification
    Then all compile and keep their results

  Scenario: Ada propagation matches the reference
    Given tests/data/uncertain_reference.tsv and measured inputs in plain order
    When the Ada overloads run with supplied and omitted correlations
    Then nominal bits, deviations and gradients agree with the reference

  Scenario: Ada reports invalid inputs
    Given negative, infinite or NaN Std_Dev values and out-of-range nominal inputs
    When an Ada overload runs
    Then Std_Dev is reported for deviations and the plain reason for nominal inputs

  Scenario: Ada displays input limit warnings
    Given a valid input whose two-deviation interval leaves its range
    When the overload runs and Image renders the Note
    Then it succeeds with near_limit naming the input

  Scenario: Ada handles corners without mixing slopes
    Given correlated inputs near seams with step s at most 0.01 u
    When the overload runs
    Then the largest deviation u+s and the scaled winning gradient are returned

  Scenario: Ada handles jumps
    Given a seam with s greater than 0.01 u
    When the overload runs
    Then the affected output is unavailable and reading it raises Unavailable_Value

  Scenario: Ada documentation introduces measured calls separately
    Given the Ada user page
    When checked against the page standards
    Then the plain example comes first and a later section compares both calls

  Scenario: Ada passes repository checks
    Given the Ada change
    When the Ada gate runs
    Then it runs the AUnit, measured and literal-call programs
