"""Generate typed similarity rows from independent powers and a scaled float mirror."""
from __future__ import annotations

import argparse
import math
import pathlib
import sys
from fractions import Fraction
from importlib import import_module

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mirror

mp = import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def cases() -> dict[str, list[tuple]]:
    """Use existing exact pi groups plus fractional, extreme and invalid cases."""
    groups = []
    for line in (ROOT / "tests/fixtures/exact.tsv").read_text().splitlines():
        f = line.split("\t")
        if f[0] == "pi_groups" and f[2] == "-":
            n = int(f[1].split(",")[0])
            h = [2 * Fraction(v) for v in f[3].split(",")[1:n + 1]]
            if len(h) == n and all(v.denominator == 1 and abs(v) <= 32 for v in h):
                group = list(map(int, h))
                if 2 in group and group not in groups:
                    groups.append(group)
        if len(groups) == 3:
            break
    assert len(groups) == 3
    pi = [(h, [1.25 + j / 8 for j in range(len(h))], None, None) for h in groups]
    proto = [(h, a, [1.5] * len(h), h.index(2)) for h, a, _, _ in pi]
    hi, lo = 1.125 * 2.0**100, 1.125 * 2.0**-100
    pi += [([1, -1], [2.5, 1.25], None, None),
           ([32, -32] * 8, [1.125] * 16, None, None),
           ([32, -32], [hi, hi], None, None), ([32, -32], [lo, lo], None, None),
           ([32], [hi], None, None), ([32], [lo], None, None),
           ([], [], None, None), ([0] * 17, [1.] * 17, None, None),
           ([33], [1.], None, None), ([0], [0.], None, None),
           ([2], [math.nan], None, None), ([2], [-1.], None, None)]
    proto += [([2, 1, -1], [2., 2.5, 1.25], [1., 1.25, 2.5], 0),
              ([-2, 1], [2.5, 1.25], [1., 2.5], 0),
              ([2] + [32, -32] * 7 + [0], [1.125] * 16, [1.25] * 16, 0),
              ([2, 32, -32], [hi, hi, hi], [1., lo, lo], 0),
              ([2, 32, -32], [lo, lo, lo], [1., hi, hi], 0),
              ([2, 32], [hi, hi], [1., lo], 0), ([], [], [], 0),
              ([0] * 17, [1.] * 17, [1.] * 17, 0), ([33], [1.], [1.], 0),
              ([2], [0.], [math.nan], 2), ([2], [1.], [math.nan], 0),
              ([1], [1.], [1.], 0)]
    return {"pi_value": pi, "prototype_value": proto}


def mirror_factors(h: list[int], a: list[float], p: list[float] | None,
                   unknown: int | None) -> tuple[list, list]:
    """Expand factors in method order solely for measuring rounding error."""
    num, den = [], []
    for j, (v, power) in enumerate(zip(a, h, strict=True)):
        c = power if p is None else 2 if j == unknown else power * h[unknown] // 2
        (num if c > 0 else den).extend([v] * abs(c))
        if p is not None and j != unknown:
            (den if c > 0 else num).extend([p[j]] * abs(c))
    return num, den


def row(t: type, name: str, case: tuple) -> str:
    """Evaluate O by exponent powers, X by float64 powers, and k by the mirror."""
    h, a, p, unknown = case
    a = [float(t(v)) for v in a]
    p = None if p is None else [float(t(v)) for v in p]
    error, o, x, k = "-", mp.mpf(0), "-", 16
    checks = [("group", not 1 <= len(h) <= 16 or any(abs(v) > 32 for v in h)),
              ("values" if p is None else "model", any(not math.isfinite(v) or v <= 0 for v in a))]
    if p is not None:
        checks += [("prototype", any(not math.isfinite(v) or v <= 0 for v in p)),
                   ("unknown", unknown >= len(h) or abs(h[unknown]) != 2)]
    bad = next((key for key, invalid in checks if invalid), None)
    if bad:
        error = f"InvalidInput:{bad}"
    else:
        exponents = [Fraction(v, 2) for v in h]
        factors = [(v, e) for v, e in zip(a, exponents, strict=True)]
        if p is not None:
            sign = exponents[unknown]
            factors = [(a[unknown], Fraction(1))]
            factors += [(v, e * sign) for j, (v, e) in enumerate(zip(a, exponents, strict=True))
                        if j != unknown]
            factors += [(v, -e * sign) for j, (v, e) in enumerate(zip(p, exponents, strict=True))
                        if j != unknown]
        o = mp.fprod(mp.mpf(v) ** (mp.mpf(e.numerator) / e.denominator) for v, e in factors)
        if o > float(np.finfo(t).max):
            error = "NoValue"
        else:
            num, den = mirror_factors(h, a, p, unknown)
            unit = mp.mpf(float(np.finfo(t).eps)) * abs(o) + float(np.finfo(t).tiny)
            measured = abs(mp.mpf(mirror.method(t, num, den, 2)) - o) / unit
            while k < 4 * measured:
                k *= 2
            try:
                external = math.prod(v ** float(e) for v, e in factors)
                if math.isfinite(external):
                    x = repr(external)
            except OverflowError:
                pass
    args = [str(len(h)), *map(str, h), *map(repr, a)]
    if p is not None:
        args += [*map(repr, p), str(unknown)]
    return "\t".join([name, ",".join(args), error, str(o), str(abs(o)), str(k), x, "-", name])


def main() -> None:
    """Write reproducible fixtures with the supplied date and package versions."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    header = (f"# gen_similarity.py 1.0; date {date}; Python {sys.version.split()[0]}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; O: 60 digits; X: float64 powers; "
              "k: power of two >= max(16, 4 mirror units); bound: k (eps scale + tiny).\n"
              "function\targs\terror\to\tscale\tk\tx\tmono\tgroup\n")
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        with mp.workdps(60):
            rows = [row(t, name, case) for name, group in cases().items() for case in group]
        (ROOT / f"tests/data/similarity{suffix}.tsv").write_text(header + "\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
