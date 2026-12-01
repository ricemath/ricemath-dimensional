# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy, scipy and fluids (the oracle environment of
the owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the input rules; route O and route S of the exact part (Gauss-Jordan over `Fraction`; Bareiss determinants, greedy column bases and Cramer's rule); the table of the named numbers with route O (mpmath, 60 digits) and route S (sum of logarithms, 100 digits); the catalog and its checks; the text form of a dimension. |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the scaled method of the crate, and the plain product that the fixtures must reject. It sets the tolerance factor `k` of each function. It is not code under test. |
| `gen_fixtures.py` | The grids (test numbers, not data of a standard; seeded random test matrices). Writes `values.tsv`, `values_f32.tsv`, `exact.tsv` and `MANIFEST`. Route X is `fluids`, numpy and scipy. It stops when routes O and S differ or when the mirror and the oracle disagree on an overflow. |

Run from the repository root (about 15 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
