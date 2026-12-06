"""Fresh oracle points for SVERIF: inputs that are not in any fixture file of the crate.

Route O is the defining product of powers in mpmath at 60 digits (tools/oracle). Route X is the
upstream package of PROVENANCE.md, used only with --upstream-src. The oracle modules are read
and imported, never changed. Packages are found on the normal path; --upstream-src PATH adds a
folder with the upstream package, and --extra-path PATH adds folders with mpmath, numpy, scipy.
Usage: python3 -I tools/sverif/fresh_points.py --date YYYY-MM-DD [--upstream-src PATH]
"""

import argparse
import importlib
import math
import pathlib
import random
import sys
from collections.abc import Callable, Sequence
from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
MAX_ARGS = 6
MAX_ROWS = 6
RANDOM = importlib.import_module("random")
MODULES = (
    "formulas",
    "mpmath",
    "numpy",
    "gen_forces2",
    "gen_forces3",
    "gen_mass2",
    "gen_heat2",
    "gen_fixtures",
)

Spec = tuple[list[str], str, list[int], list[int], int]
Seen = dict[int, set[tuple[str, tuple[float, ...]]]]

HEAT2: dict[str, Spec] = {
    "jakob": (["cp", "dt", "h_fg"], "PSP", [0, 1], [2], 1),
    "stefan": (["cp", "dt", "l_f"], "PSP", [0, 1], [2], 1),
    "graetz": (["v", "d", "x", "alpha"], "NPPP", [0, 1, 1], [2, 3], 1),
    "boiling": (["q", "mass_flux", "h_fg"], "NPP", [0], [1, 2], 1),
}


def parse() -> argparse.Namespace:
    """Parse the command line."""
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--date", required=True)
    p.add_argument("--upstream-src", default="")
    p.add_argument("--extra-path", action="append", default=[])
    return p.parse_args()


def load(args: argparse.Namespace) -> dict[str, ModuleType]:
    """Import the oracle modules and the numeric packages."""
    sys.path.extend(args.extra_path)
    if args.upstream_src:
        sys.path.append(args.upstream_src)
    sys.path.insert(0, str(ORACLE))
    mods = {name: importlib.import_module(name) for name in MODULES}
    if args.upstream_src:
        mods["fluids"] = importlib.import_module("fluids")
    return mods


def table(mods: dict[str, ModuleType]) -> dict[str, Spec]:
    """Return every float function: names, rules, numerator and denominator indices, root."""
    fo = mods["formulas"]
    out: dict[str, Spec] = {}
    for name in fo.NUMBERS:
        args, num, den, root = fo.spec_of(name)
        names = [a[0] for a in args]
        rules = "".join(a[1] for a in args)
        ni = [names.index(n) for n in num]
        di = [names.index(n) for n in den]
        out[name] = (names, rules, ni, di, root)
    for key in ("gen_forces2", "gen_forces3", "gen_mass2"):
        out.update(
            {
                name: (d[0].split(), d[1].replace("F", "S"), d[2], d[3], d[4])
                for name, d in mods[key].DEFS.items()
            }
        )
    out.update(HEAT2)
    return out


def oracle(mp: ModuleType, spec: Spec, a: Sequence[float]) -> object:
    """Return the route O value: the defining product of powers at 60 digits."""
    with mp.workdps(60):
        p = mp.mpf(1)
        for i in spec[2]:
            p *= mp.mpf(a[i])
        for i in spec[3]:
            p /= mp.mpf(a[i])
        return mp.sqrt(p) if spec[4] == 2 else p


def plain32(np_: ModuleType, spec: Spec, a: Sequence[float]) -> object:
    """Return the plain f32 evaluation, used to find points that leave the f32 range."""
    f = np_.float32
    with np_.errstate(all="ignore"):
        n = f(1)
        for i in spec[2]:
            n = f(n * f(a[i]))
        d = f(1)
        for i in spec[3]:
            d = f(d * f(a[i]))
        r = f(n / d)
        return f(np_.sqrt(r)) if spec[4] == 2 else r


def sample(rng: random.Random, rule: str) -> float:
    """Draw one input value for a rule letter."""
    v = rng.uniform(0.5, 8.0)
    return -v if rule in "SZF" and rng.random() < 0.3 else v


def edge_points(rng: random.Random, spec: Spec) -> list[list[float]]:
    """Draw two inner points and two points near the ends of the main range."""
    rules = spec[1]
    pts = [[sample(rng, r) * 2.0 ** rng.randint(-4, 4) for r in rules] for _ in range(2)]
    end = next((i for i, r in enumerate(rules) if r != "P"), 0)
    for scale in (-60, 60):
        a = [sample(rng, r) for r in rules]
        a[end] = abs(a[end]) * 2.0**scale
        pts.append(a)
    return pts


def exponents(rng: random.Random, net: list[int]) -> list[int]:
    """Draw binary exponents whose weighted sum is zero, or return an empty list."""
    n = len(net)
    free = [i for i in range(n) if net[i]]
    k = [rng.randint(-60, 60) if net[i] else 0 for i in range(n)]
    last = free[-1]
    rest = sum(net[i] * k[i] for i in free[:-1])
    if rest % net[last]:
        return []
    k[last] = -rest // net[last]
    return k if abs(k[last]) <= 60 else []


def regime_point(np_: ModuleType, spec: Spec, rng: random.Random) -> list[float]:
    """Find a point whose f32 result leaves the normal f32 range, or return an empty list."""
    rules = spec[1]
    net = [spec[2].count(i) - spec[3].count(i) for i in range(len(spec[0]))]
    tiny = np_.finfo(np_.float32).tiny
    for _ in range(4000):
        k = exponents(rng, net)
        if not k:
            continue
        a = [abs(sample(rng, r)) * 2.0**e for r, e in zip(rules, k, strict=True)]
        p = plain32(np_, spec, a)
        if not np_.isfinite(p) or p == 0 or abs(p) < tiny:
            return a
    return []


def draw(np_: ModuleType, spec: Spec, rng: random.Random) -> list[list[float]]:
    """Draw the candidate points of one function."""
    pts = edge_points(rng, spec)
    extra = regime_point(np_, spec, rng)
    if extra:
        pts.append(extra)
    return pts


def parse_row(line: str) -> list[tuple[str, tuple[float, ...]]]:
    """Return the function and inputs of a fixture row, or an empty list for other lines."""
    f = line.split("\t")
    if line.startswith("#") or len(f) < 2 or f[0] == "function":
        return []
    try:
        point = tuple(float(x) for x in f[1].split(","))
    except ValueError:
        return []
    return [(f[0], point)]


def load_seen() -> Seen:
    """Read every input row of the fixture and data files of the crate."""
    seen: Seen = {64: set(), 32: set()}
    files = [(64, "tests/fixtures/values.tsv"), (32, "tests/fixtures/values_f32.tsv")]
    files.extend(
        (32 if d.stem.endswith("_f32") else 64, f"tests/data/{d.name}")
        for d in (ROOT / "tests" / "data").glob("*.tsv")
    )
    for bits, rel in files:
        for line in (ROOT / rel).read_text(encoding="utf-8").splitlines():
            seen[bits].update(parse_row(line))
    return seen


def heat_upstream(core: ModuleType) -> dict[str, Callable[[list[float]], float]]:
    """Return the upstream calls of the heat functions."""
    return {
        "graetz": lambda a: core.Graetz_heat(*a[:3], alpha=a[3]),
        "boiling": lambda a: core.Boiling(a[1], a[0], a[2]),
        "jakob": lambda a: core.Jakob(a[0], a[2], a[1]),
        "stefan": lambda a: core.Jakob(a[0], a[2], a[1]),
    }


def upstream_value(mods: dict[str, ModuleType], name: str, r64: Sequence[float]) -> object:
    """Return the route X value of one point, or None when the upstream code has none."""
    fo, gf, g2 = mods["formulas"], mods["gen_fixtures"], mods["gen_forces2"]
    a = list(r64)
    heat = heat_upstream(mods["fluids"].core)
    try:
        if name in fo.NUMBERS:
            return gf.x_value(name, a)
        if name in g2.EXTERNAL:
            return g2.EXTERNAL[name](a)
        if name in heat:
            return heat[name](a)
    except (ValueError, ZeroDivisionError, TypeError):
        return None
    return None


def accepted(mp: ModuleType, xv: object, o64: object) -> str:
    """Return the upstream value as text when it agrees with route O, else a dash."""
    if xv is None or not math.isfinite(xv):
        return "-"
    if abs(mp.mpf(xv) - o64) <= mp.mpf("1e-9") * abs(o64):
        return repr(float(xv))
    return "-"


def usable(
    np_: ModuleType,
    spec: Spec,
    r64: Sequence[float],
    r32: Sequence[float],
    outs: Sequence[object],
) -> bool:
    """Return True when the point and both oracle values are inside the f32 normal range."""
    info = np_.finfo(np_.float32)
    tiny, big = float(info.tiny), float(info.max)
    if any(v == 0 for v in r64):
        return False
    if not all(tiny < abs(o) < big for o in outs):
        return False
    if any(abs(v) < tiny or abs(v) > big for v in r32):
        return False
    return all(v > 0 for v, r in zip(r32, spec[1], strict=True) if r == "P")


def check_number(
    mods: dict[str, ModuleType],
    name: str,
    r64: Sequence[float],
    o64: object,
) -> None:
    """Check route O against the closed form of the oracle for a dimensionless number."""
    fo, mp = mods["formulas"], mods["mpmath"]
    if name in fo.NUMBERS:
        s = fo.number_s(name, list(r64))
        assert abs(s - o64) <= mp.mpf("1e-45") * abs(o64), name


def format_row(
    mp: ModuleType,
    name: str,
    r64: Sequence[float],
    outs: Sequence[object],
    x: str,
) -> str:
    """Build one tsv row."""
    cols = [*(repr(v) for v in r64), *["-"] * (MAX_ARGS - len(r64))]
    return "\t".join([name, *cols, mp.nstr(outs[0], 17), mp.nstr(outs[1], 17), x])


def rows_for(mods: dict[str, ModuleType], name: str, spec: Spec, seen: Seen) -> list[str]:
    """Build the tsv rows of one function."""
    np_, mp = mods["numpy"], mods["mpmath"]
    rng = RANDOM.Random(f"sverif-{name}")
    out: list[str] = []
    for a in draw(np_, spec, rng):
        if len(out) >= MAX_ROWS:
            break
        r64 = tuple(float(np_.float64(v)) for v in a)
        r32 = tuple(float(np_.float32(v)) for v in a)
        if (name, r64) in seen[64] or (name, r32) in seen[32]:
            continue
        outs = (oracle(mp, spec, r64), oracle(mp, spec, r32))
        if not usable(np_, spec, r64, r32, outs):
            continue
        check_number(mods, name, r64, outs[0])
        x = accepted(mp, upstream_value(mods, name, r64), outs[0]) if "fluids" in mods else "-"
        out.append(format_row(mp, name, r64, outs, x))
    return out


def main() -> None:
    """Write the tsv file."""
    args = parse()
    mods = load(args)
    mp = mods["mpmath"]
    up = mods["fluids"].__version__ if "fluids" in mods else "none"
    lines = [
        f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mp.__version__} "
        f"upstream {up}",
        "# columns: function, a0..a5 (- unused), o64 = route O at the f64 arguments, "
        "o32 = route O at the arguments rounded to f32, x = upstream value (f64) or -",
        "function\ta0\ta1\ta2\ta3\ta4\ta5\to64\to32\tx",
    ]
    seen = load_seen()
    for name, spec in table(mods).items():
        lines.extend(rows_for(mods, name, spec, seen))
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
