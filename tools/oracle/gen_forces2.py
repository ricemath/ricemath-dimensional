"""Generate force-number rows using mpmath (60 digits), fluids and the float mirror."""
from __future__ import annotations

import argparse
import math
import pathlib
import sys

import fluids
import mpmath as mp
import numpy as np
import scipy
from fluids import core

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mirror

# Argument names, input rules, ordered numerator and denominator indices, root.
DEFS = {
    "archimedes": ("rho drho g l mu", "PFPPP", [0, 1, 2, 3, 3, 3], [4, 4], 1),
    "galilei": ("g l nu", "PPP", [0, 1, 1, 1], [2, 2], 1),
    "morton": ("g mu drho rho sigma", "PNFPP", [0, 1, 1, 1, 1, 2], [3, 3, 4, 4, 4], 1),
    "ohnesorge": ("mu rho sigma l", "NPPP", [0, 0], [1, 2, 3], 2),
    "dean": ("rho v d mu dc", "PNPPP", [0, 0, 1, 1, 2, 2, 2], [3, 3, 4], 2),
}
EXTERNAL = {
    "archimedes": lambda a: core.Archimedes(a[3], a[0], a[0] + a[1], a[4], a[2]),
    "galilei": lambda a: core.Archimedes(a[1], 1, 2, a[2], a[0]),
    "morton": lambda a: core.Morton(a[3], a[3] - a[2], a[1], a[4], a[0]),
    "ohnesorge": lambda a: core.Ohnesorge(a[3], a[1], a[0], a[2]),
    "dean": lambda a: core.Dean(a[0] * a[1] * a[2] / a[3], a[2], a[4]),
}


def cases(name: str, h: float) -> list[list[float]]:
    """Cover monotonicity, zeros, signs, intermediate overflow and invalid arguments."""
    names, rules, num, den, _ = DEFS[name]
    base = [1.25] * len(rules)
    zero = next((i for i, r in enumerate(rules) if r != "P"), 0)
    extreme = {"archimedes": [h, h, 1, 1, h], "galilei": [1, h, h],
               "morton": [1, h, 1, h, h], "ohnesorge": [h, h, 1, h],
               "dean": [h, 1, 1, h, 1]}[name]
    result = [base, [2.5, *base[1:]], [*base], [*base], extreme]
    result[2][zero] = 0
    result[3][rules.index("F") if "F" in rules else zero] = -1 if "F" in rules else 0.5
    powers = [num.count(i) - den.count(i) for i in range(len(names.split()))]
    result += [[h ** (-1 if p > 0 else 1) for p in powers],
               [h ** (1 if p > 0 else -1) for p in powers]]
    for i in (0, len(rules) - 1, len(rules) // 2):
        bad = base.copy()
        bad[i] = math.nan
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
                    if index == 4:
                        assert not abs(mp.mpf(mirror.plain(t, num, den, root)) - o) <= k * unit
                    if index < 4:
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
    mp.mp.dps = 60
    header = (f"# gen_forces2.py 1.0; date {date}; Python {sys.version.split()[0]}\n"
              f"# mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {scipy.__version__}; fluids {fluids.__version__}\n"
              "# O: 60 digits; X: fluids.core; P: mono. k: power of 2 >= max(16, 4 mirror units).\n"
              "# Bound: k (eps scale + tiny); typed args; five plain-overflow cases per type.\n"
              "function\targs\terror\to\tscale\tk\tx\tmono\tgroup\n")
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(exist_ok=True)
    for suffix, t, exponent in (("", np.float64, 600), ("_f32", np.float32, 80)):
        text = header + "\n".join(rows(t, 2.0**exponent)) + "\n"
        (target / f"forces2{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
