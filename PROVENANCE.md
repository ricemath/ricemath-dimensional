# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the float oracle (route O at 60 digits, route S at 100 digits), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float32 and float64 mirror of the scaled method (tolerance factors); `matrix_rank` and `int64` products for route X |
| scipy | 1.18.1 | BSD-3-Clause | documentation | `scipy.linalg.null_space` for route X of the nullspace dimension |
| fluids | 1.3.1 | MIT | documentation | `fluids.core` called for route X values of the named numbers; source not read |
| Python standard library | 3.14.4 | PSF | documentation | `fractions.Fraction` for the exact oracle; the generator and the gate checks |
| Textbooks of fluid mechanics, heat and mass transfer (for example Incropera and DeWitt; Bird, Stewart and Lightfoot) | - | copyright | not read | the definitions of the named numbers as recalled (`read: none`) |
| E. Buckingham, the pi theorem | - | - | not read | named by the plan row; the theorem as recalled (`read: none`) |
| pint, sympy.physics.units, uom | - | BSD-3-Clause, BSD-3-Clause, MIT OR Apache-2.0 | not read | units libraries: not read, not ported |
| `linalg-small` (ricemath) | - | - | not used | named by the plan row; a private elimination is used instead (offline gate) |

Values: mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 and fluids 1.3.1 (Python 3.14.4, the oracle environment of
the owner). The generator calls these packages for values. Their source code was not read.

The Rust code is written new from the mathematics: exact Gauss-Jordan elimination, the nullspace of a
reduced row echelon form, the defining products of the named numbers, and the mantissa-exponent product of
powers. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of any units or dimensional
analysis library while writing this repository. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
