Feature: Dimensional COBOL measured entries
  Each scenario is proved by a Rust test in tests/dimensional_cobol.rs, which compiles
  cobol/tests/measured.cob, cobol/examples/notes.cob and a driver made from the reference rows
  with cobc. This project has no Python tests, so no step module exists.

  Scenario: COBOL examples demonstrate compatible calls
    Given the original COBOL examples and the new example program
    When compiled and run
    Then plain calls keep their output and the example shows -U entries and note text

  Scenario: COBOL propagation matches the reference
    Given tests/data/uncertain_reference.tsv
    When the -U entries pass measured inputs and arrays by reference to the C propagate functions
    Then values, deviations and gradients match and the nominal bits equal the plain call

  Scenario: COBOL reports invalid inputs
    Given negative, infinite or NaN deviations and an invalid nominal input
    When a -U entry runs
    Then std_dev is reported for deviations and the plain reason for nominal inputs

  Scenario: COBOL displays input limit warnings
    Given a valid input whose two-deviation interval leaves its range
    When the example reads the note and calls NOTE-TEXT-U
    Then the status is success and the text is near_limit naming the input

  Scenario: COBOL preserves corner gradients
    Given correlated inputs near seams
    When a -U entry runs
    Then the largest deviation and the gradient are returned with near_limit

  Scenario: COBOL preserves jump reasons
    Given a seam with s greater than 0.01 u
    When a -U entry runs
    Then the call fails with the unavailable status and writes no result

  Scenario: COBOL documentation introduces measured calls separately
    Given the COBOL user page cobol/README.md
    When checked against the page standards
    Then the plain example comes first and a later section compares both calls

  Scenario: All available dimensional bindings pass the gate
    Given the combined change
    When the importer tests and tools/gate.sh run offline
    Then they pass
