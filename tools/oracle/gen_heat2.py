"""Generate heat2 test numbers: mpmath route O, fluids route X and a scaled mirror bound."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import sys

import fluids
import mpmath as mp
import numpy as np
import scipy
from fluids import core

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mirror

ROOT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
NAMES = {"jakob": ["cp", "dt", "h_fg"], "stefan": ["cp", "dt", "l_f"],
         "graetz": ["v", "d", "x", "alpha"], "boiling": ["q", "mass_flux", "h_fg"]}


def factors(name: str, a: list[float]) -> tuple[list[float], list[float]]:
    """Return the defining numerator and denominator factors in method order."""
    if name == "graetz":
        return [a[0], a[1], a[1]], a[2:]
    if name == "boiling":
        return a[:1], a[1:]
    return a[:2], a[2:]


def external(name: str, a: list[float]) -> float:
    """Call fluids for route X without reading its source."""
    if name == "graetz":
        return core.Graetz_heat(*a[:3], alpha=a[3])
    if name == "boiling":
        return core.Boiling(a[1], a[0], a[2])
    return core.Jakob(a[0], a[2], a[1])


def generate(t: type, date: str) -> str:
    """Build rows with exact typed arguments and a per-row mirror-derived bound."""
    info = np.finfo(t)
    high = 2.0 ** (int(info.maxexp) * 3 // 4)
    lines = [(f"# gen_heat2.py 1.0; Python {platform.python_version()}; mpmath {mp.__version__}; "
             f"numpy {np.__version__}; scipy {scipy.__version__}; "
              f"fluids {fluids.__version__}; date {date}"),
"# O: 60 digits; k: power of two >= max(16, 4*mirror error/(eps*scale+tiny)); X: fluids",
             "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"]
    for name, names in NAMES.items():
        base = [1.3, 2.7, 3.1, 4.3][:len(names)]
        zero = base.copy()
        zero[1 if name in {"jakob", "stefan"} else 0] = 0.0
        hard = [high, high, high] if name != "graetz" else [1.0, high, high, 1.0]
        overflow = [high, high, 1.0] if name != "graetz" else [high, high, 1.0, 1.0]
        if name == "boiling":
            overflow = [high, 1.0 / high, 1.0 / high]
        signed = base.copy()
        signed_index = 1 if name in {"jakob", "stefan"} else 0
        signed[signed_index] *= -1 if signed_index else 1e-30
        cases = [(base, "-", "up"), ([2 * base[0], *base[1:]], "-", "up"),
                 (zero, "-", "-"), (signed, "-", "-"), (hard, "-", "-"),
                 (overflow, "NoValue", "-")]
        for i, arg in enumerate(names):
            bad = base.copy()
            bad[i] = math.nan if arg == "dt" else -1.0
            cases.append((bad, f"InvalidInput:{arg}", "-"))
        for values, error, mono in cases:
            a = [float(t(v)) for v in values]
            fields = [name, ",".join(map(repr, a)), error, "-", "-", "-", "-", mono, name]
            if error == "-":
                num, den = factors(name, a)
                o = mp.fprod(map(mp.mpf, num)) / mp.fprod(map(mp.mpf, den))
                unit = mp.mpf(float(info.eps)) * abs(o) + float(info.tiny)
                err = abs(mp.mpf(mirror.method(t, num, den, 1)) - o) / unit
                k = 2 ** max(4, math.ceil(math.log2(max(1.0, float(4 * err)))))
                x = external(name, a)
                keep = math.isfinite(x) and abs(mp.mpf(x) - o) <= mp.mpf("1e-9") * abs(o)
                fields[3:7] = [mp.nstr(o, 61), mp.nstr(abs(o), 61), str(k),
                               repr(x) if keep else "-"]
                if values == hard:
                    with np.errstate(all="ignore"):
                        plain = float(np.prod(np.array(num, dtype=t)) /
                                      np.prod(np.array(den, dtype=t)))
                    assert abs(mp.mpf(plain) - o) > k * unit
            lines.append("\t".join(fields))
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write both types; an explicit date makes generation repeatable."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    ROOT.mkdir(parents=True, exist_ok=True)
    for t, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        (ROOT / f"heat2{suffix}.tsv").write_text(generate(t, date), encoding="utf-8")


if __name__ == "__main__":
    main()
