"""Fresh oracle points for SVERIF: inputs that are not in any fixture file of the crate.

Route O is the defining product of powers in mpmath at 60 digits (tools/oracle). Route X is the
upstream package of PROVENANCE.md, used only with --upstream-src. The oracle modules are read
and imported, never changed. Packages are found on the normal path; --upstream-src PATH adds a
folder with the upstream package, and --extra-path PATH adds folders with mpmath, numpy, scipy.
Usage: python3 -I tools/sverif/fresh_points.py --date YYYY-MM-DD [--upstream-src PATH]
"""

import argparse
import math
import pathlib
import random
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
MAX_ARGS = 6


def parse() -> argparse.Namespace:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--date", required=True)
    p.add_argument("--upstream-src", default=None)
    p.add_argument("--extra-path", action="append", default=[])
    return p.parse_args()


def table(fo, g2, g3, m2, np_):
    """Every float function: names, rules, numerator indices, denominator indices, root."""
    t = {}
    for name in fo.NUMBERS:
        args, num, den, root = fo.spec_of(name)
        names = [a[0] for a in args]
        t[name] = (names, "".join(a[1] for a in args), [names.index(n) for n in num],
                   [names.index(n) for n in den], root)
    for mod in (g2, g3, m2):
        for name, (names, rules, ni, di, root) in mod.DEFS.items():
            t[name] = (names.split(), rules.replace("F", "S"), ni, di, root)
    heat2 = {"jakob": (["cp", "dt", "h_fg"], "PSP", [0, 1], [2], 1),
             "stefan": (["cp", "dt", "l_f"], "PSP", [0, 1], [2], 1),
             "graetz": (["v", "d", "x", "alpha"], "NPPP", [0, 1, 1], [2, 3], 1),
             "boiling": (["q", "mass_flux", "h_fg"], "NPP", [0], [1, 2], 1)}
    t.update(heat2)
    return t


def oracle(mp, spec, a):
    names, rules, ni, di, root = spec
    with mp.workdps(60):
        p = mp.mpf(1)
        for i in ni:
            p *= mp.mpf(a[i])
        for i in di:
            p /= mp.mpf(a[i])
        return mp.sqrt(p) if root == 2 else p


def plain32(np_, spec, a):
    _, _, ni, di, root = spec
    f = np_.float32
    with np_.errstate(all="ignore"):
        n = f(1)
        for i in ni:
            n = f(n * f(a[i]))
        d = f(1)
        for i in di:
            d = f(d * f(a[i]))
        r = f(n / d)
        return f(np_.sqrt(r)) if root == 2 else r


def draw(mp, np_, spec, rng):
    names, rules, ni, di, root = spec
    n = len(names)

    def val(rule, lo=0.5, hi=8.0):
        v = rng.uniform(lo, hi)
        return -v if rule in "SZF" and rng.random() < 0.3 else v

    pts = []
    for _ in range(2):
        pts.append([val(r) * 2.0 ** rng.randint(-4, 4) for r in rules])
    end = next((i for i, r in enumerate(rules) if r != "P"), 0)
    for scale in (-60, 60):
        a = [val(r) for r in rules]
        a[end] = abs(a[end]) * 2.0 ** scale
        pts.append(a)
    net = [ni.count(i) - di.count(i) for i in range(n)]
    free = [i for i in range(n) if net[i]]
    for _ in range(4000):
        k = [rng.randint(-60, 60) if net[i] else 0 for i in range(n)]
        last = free[-1]
        rest = sum(net[i] * k[i] for i in free[:-1])
        if rest % net[last]:
            continue
        k[last] = -rest // net[last]
        if abs(k[last]) > 60:
            continue
        a = [abs(val(r)) * 2.0 ** k[i] for i, r in enumerate(rules)]
        p = plain32(np_, spec, a)
        if not np_.isfinite(p) or p == 0 or abs(p) < np_.finfo(np_.float32).tiny:
            pts.append(a)
            break
    return pts


def main() -> None:
    args = parse()
    for p in args.extra_path:
        sys.path.append(p)
    if args.upstream_src:
        sys.path.append(args.upstream_src)
    sys.path.insert(0, str(ORACLE))
    import formulas as fo
    import mpmath as mp
    import numpy as np_
    import gen_forces2 as g2
    import gen_forces3 as g3
    import gen_mass2 as m2
    import gen_heat2 as h2
    import gen_fixtures as gf
    up = "none"
    core = None
    if args.upstream_src:
        import fluids
        up = fluids.__version__
        core = fluids.core
    spec_all = table(fo, g2, g3, m2, np_)
    seen = {64: set(), 32: set()}
    files = [(64, "tests/fixtures/values.tsv"), (32, "tests/fixtures/values_f32.tsv")]
    for d in (ROOT / "tests" / "data").glob("*.tsv"):
        files.append((32 if d.stem.endswith("_f32") else 64, f"tests/data/{d.name}"))
    for bits, rel in files:
        for line in (ROOT / rel).read_text(encoding="utf-8").splitlines():
            f = line.split("\t")
            if line.startswith("#") or len(f) < 2 or f[0] == "function":
                continue
            try:
                seen[bits].add((f[0], tuple(float(x) for x in f[1].split(","))))
            except ValueError:
                continue
    h2x = {"graetz": lambda a: core.Graetz_heat(*a[:3], alpha=a[3]),
           "boiling": lambda a: core.Boiling(a[1], a[0], a[2]),
           "jakob": lambda a: core.Jakob(a[0], a[2], a[1]),
           "stefan": lambda a: core.Jakob(a[0], a[2], a[1])}
    lines = [f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mp.__version__} "
             f"upstream {up}",
             "# columns: function, a0..a5 (- unused), o64 = route O at the f64 arguments, "
             "o32 = route O at the arguments rounded to f32, x = upstream value (f64) or -",
             "function\ta0\ta1\ta2\ta3\ta4\ta5\to64\to32\tx"]
    for name, spec in spec_all.items():
        rng = random.Random(f"sverif-{name}")
        kept = 0
        for a in draw(mp, np_, spec, rng):
            r64 = tuple(float(np_.float64(v)) for v in a)
            r32 = tuple(float(np_.float32(v)) for v in a)
            if (name, r64) in seen[64] or (name, r32) in seen[32] or kept >= 6:
                continue
            o64 = oracle(mp, spec, r64)
            o32 = oracle(mp, spec, r32)
            tiny32 = float(np_.finfo(np_.float32).tiny)
            big32 = float(np_.finfo(np_.float32).max)
            if any(r64[i] == 0 for i in range(len(r64))) or not (
                    tiny32 < abs(o32) < big32 and tiny32 < abs(o64) < big32):
                continue
            if any(abs(v) < tiny32 or abs(v) > big32 for v in r32) or \
                    spec[1].count("P") and any(
                        v <= 0 for v, r in zip(r32, spec[1]) if r == "P"):
                continue
            if name in fo.NUMBERS:
                s = fo.number_s(name, list(r64))
                assert abs(s - o64) <= mp.mpf("1e-45") * abs(o64), name
            x = "-"
            if core is not None:
                try:
                    if name in fo.NUMBERS:
                        xv = gf.x_value(name, list(r64))
                    elif name in g2.EXTERNAL:
                        xv = g2.EXTERNAL[name](list(r64))
                    elif name in h2x:
                        xv = h2x[name](list(r64))
                    else:
                        xv = None
                except (ValueError, ZeroDivisionError, TypeError):
                    xv = None
                if xv is not None and math.isfinite(xv) and abs(
                        mp.mpf(xv) - o64) <= mp.mpf("1e-9") * abs(o64):
                    x = repr(float(xv))
            cols = [repr(v) for v in r64] + ["-"] * (MAX_ARGS - len(r64))
            lines.append("\t".join([name, *cols, mp.nstr(o64, 17), mp.nstr(o32, 17), x]))
            kept += 1
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    del h2


main()
