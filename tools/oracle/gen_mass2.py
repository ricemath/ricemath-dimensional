"""Generate mass-number rows with mpmath, independent float64 forms and a scaled mirror."""
from __future__ import annotations

import argparse
import math
import pathlib
import sys
from importlib import import_module

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mirror

fluids = import_module("fluids")
mp = import_module("mpmath")
scipy = import_module("scipy")
core = import_module("fluids.core")
DEFS = {
    "damkohler": ("k l v", "NPP", [0, 1], [2], 1),
    "thiele_modulus": ("l k d", "NNP", [0, 0, 1], [2], 2),
    "mass_stanton": ("hm v", "NP", [0], [1], 1),
    "mass_biot": ("hm l d", "NPP", [0, 1], [2], 1),
}
EXTERNAL = {
    "damkohler": lambda a: a[0] * a[1] / a[2],
    "thiele_modulus": lambda a: a[0] * math.sqrt(a[1] / a[2]),
    "mass_stanton": lambda a: core.Stanton(a[0], a[1], 1, 1),
    "mass_biot": lambda a: core.Biot(a[0], a[1], a[2]),
}

def cases(name: str, h: float) -> list[list[float]]:
    """Sweep the first factor and cover zeros, extreme ranges and every argument."""
    _, rules, _, _, _ = DEFS[name]
    base = [1.25] * len(rules)
    extreme = [h, 1 / h] if name == "mass_stanton" else [h, h, h]
    result = [base, [2.5, *base[1:]], [0, *base[1:]], extreme]
    result.append([h, 1 / h] if name == "mass_stanton" else [h, h, 1 / h])
    if name == "thiele_modulus":
        result.append([h, 0, 1 / h])
    for i, rule in enumerate(rules):
        bad = base.copy()
        bad[i:] = [math.nan] * (len(rules) - i)
        result.append(bad)
        bad = base.copy()
        bad[i] = 0 if rule == "P" else -1
        result.append(bad)
    return result

def rows(t: type, h: float) -> list[str]:
    """Emit oracle values, errors and power-of-two bounds from mirror errors."""
    output = []
    for name, (names, rules, ni, di, root) in DEFS.items():
        for index, values in enumerate(cases(name, h)):
            a = [float(t(v)) for v in values]
            bad = next((n for n, r, v in zip(names.split(), rules, a, strict=True)
                        if not math.isfinite(v) or (r == "P" and v <= 0) or (r == "N" and v < 0)),
                       None)
            error, o, k, x = "-", mp.mpf(0), 16, "-"
            if bad:
                error = f"InvalidInput:{bad}"
            else:
                num, den = [a[i] for i in ni], [a[i] for i in di]
                o = mp.fprod(mp.mpf(v) for v in num) / mp.fprod(mp.mpf(v) for v in den)
                if root == 2:
                    o = mp.sqrt(o)
                if abs(o) > float(np.finfo(t).max):
                    error = "NoValue"
                else:
                    unit = mp.mpf(float(np.finfo(t).eps)) * abs(o) + float(np.finfo(t).tiny)
                    measured = abs(mp.mpf(mirror.method(t, num, den, root)) - o) / unit
                    while k < 4 * measured:
                        k *= 2
                    if index == 3:
                        assert not abs(mp.mpf(mirror.plain(t, num, den, root)) - o) <= k * unit
                    if index < 3:
                        x = repr(EXTERNAL[name](a))
                        assert abs(mp.mpf(float(x)) - o) <= k * unit
            output.append("\t".join([name, ",".join(map(repr, a)), error, str(o), str(abs(o)),
                                     str(k), x, "up" if index < 2 else "-", name]))
    return output

def main() -> None:
    """Write reproducible data with a caller-supplied date and complete provenance header."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    header = (f"# gen_mass2.py 1.0; date {date}; Python {sys.version.split()[0]}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
              f"fluids {fluids.__version__}; O: 60 digits; X: fluids.core Stanton/Biot, "
              "separate float64 Da/phi; P: mono. k: power of 2 >= max(16, 4 mirror units), "
              "root 2 for phi. Bound: k (eps scale + tiny); typed args; "
              "Da/phi/Bi plain-overflow cases; Stanton has no intermediate product.\n"
              "function\targs\terror\to\tscale\tk\tx\tmono\tgroup\n")
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for suffix, t, exponent in (("", np.float64, 600), ("_f32", np.float32, 80)):
        with mp.workdps(60):
            text = header + "\n".join(rows(t, 2.0**exponent)) + "\n"
        (target / f"mass2{suffix}.tsv").write_text(text, encoding="utf-8")

if __name__ == "__main__":
    main()
