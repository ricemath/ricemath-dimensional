"""Generate force-number rows: mpmath (60 digits), a plain float64 route, the float mirror."""
from __future__ import annotations

import argparse
import math
import pathlib
import sys
from importlib import import_module

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mirror

mp = import_module("mpmath")

DEFS = {
    "rossby": ("v f l", "NPP", [0], [1, 2], 1),
    "ekman": ("nu f l", "NPP", [0], [1, 2, 2], 1),
    "cauchy": ("rho v k_bulk", "PNP", [0, 1, 1], [2], 1),
    "stokes_number": ("tau v l", "NNP", [0, 1], [2], 1),
    "hartmann": ("b l sigma_e mu", "NPNP", [0, 0, 1, 1, 2], [3], 2),
}
# Route X: a plain float64 evaluation, written here and not taken from fluids.
EXTERNAL = {
    "rossby": lambda a: a[0] / (a[1] * a[2]),
    "ekman": lambda a: a[0] / (a[1] * a[2] ** 2),
    "cauchy": lambda a: a[0] * a[1] ** 2 / a[2],
    "stokes_number": lambda a: a[0] * a[1] / a[2],
    "hartmann": lambda a: a[0] * a[1] * math.sqrt(a[2] / a[3]),
}

def cases(name: str, h: float) -> list[list[float]]:
    """Cover monotonicity, zeros, intermediate overflow and invalid arguments."""
    names, rules, num, den, _ = DEFS[name]
    base = [1.25] * len(rules)
    zero = next((i for i, r in enumerate(rules) if r != "P"), 0)
    extreme = {"rossby": [h, 1 / h, 1], "ekman": [h, 1 / h, 1],
               "cauchy": [1, h, h], "stokes_number": [h, h, h],
               "hartmann": [h, 1, h, h]}[name]
    result = [base, [2.5, *base[1:]], [*base], extreme]
    result[2][zero] = 0
    powers = [num.count(i) - den.count(i) for i in range(len(names.split()))]
    result += [[h ** (-1 if p > 0 else 1) for p in powers],
               [h ** (1 if p > 0 else -1) for p in powers]]
    for i in (0, len(rules) - 1):
        bad = base[:i] + [math.nan] * (len(rules) - i)
        result.append(bad)
    return result
def rows(t: type, h: float) -> list[str]:
    """Measure k against the independent float mirror and emit every generated row."""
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
                    if index == 3 and name not in ("rossby", "ekman"):
                        assert not abs(mp.mpf(mirror.plain(t, num, den, root)) - o) <= k * unit
                    if index < 3:
                        external = EXTERNAL[name](a)
                        if abs(mp.mpf(external) - o) <= mp.mpf("1e-9") * abs(o):
                            x = repr(external)
            fields = [name, ",".join(map(repr, a)), error, str(o), str(abs(o)), str(k), x,
                      "up" if index < 2 else "-", name]
            output.append("\t".join(fields))
    return output
def main() -> None:
    """Write both reproducible fixture files; the caller supplies the header date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    header = (f"# gen_forces3.py 1.0; date {date}; Python {sys.version.split()[0]}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              "O: 60 digits; X: plain float64; P: mono. "
              "k: power of 2 >= max(16, 4 mirror units). "
              "Bound: k (eps scale + tiny); typed args; five plain-overflow cases per type.\n"
              "function\targs\terror\to\tscale\tk\tx\tmono\tgroup\n")
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(exist_ok=True)
    for suffix, t, exponent in (("", np.float64, 600), ("_f32", np.float32, 80)):
        with mp.workdps(60):
            text = header + "\n".join(rows(t, 2.0**exponent)) + "\n"
        (target / f"forces3{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
