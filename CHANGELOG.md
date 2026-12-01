# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt`, `frexp`, `ldexp`), `Error` with the input
  rules, the scaled product of powers, `Rational` (exact, checked), `Dimension` (7 SI base exponents) with
  its constants and checked operations.
- `matrix`: `Echelon` (exact reduced row echelon form), `rank`, `product_dimension`; `flow`: `reynolds`,
  `reynolds_kinematic`, `mach`, `froude`, `euler`; unit tests and the replay of every fixture row.
- Stub modules and specs for the other 23 functions; fixtures for all 33 functions from an mpmath and
  `Fraction` oracle with an independent second route; fixture and spec checks in the gate.
