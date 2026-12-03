"""Write tests/fixtures/values.tsv, values_f32.tsv, exact.tsv and MANIFEST of ricemath-dimensional.

Run from the repository root: nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date D.
Route O and route S come from formulas.py; the generator stops when they differ (float part: by
more than 1e-45 relative; exact part: at all). The tolerance factor k of each float row comes
from the float mirror (mirror.py). Route X: the Python package `fluids` (float part) and numpy and
scipy (ranks and nullspace dimensions of the exact part), independent packages called for values.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import random
import sys
import warnings
from contextlib import contextmanager

import fluids
import mpmath
import numpy as np
import scipy
from fluids import core
from scipy import linalg

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from typing import TYPE_CHECKING

import formulas as fo
import mirror as mi

if TYPE_CHECKING:
    from collections.abc import Iterator
    from fractions import Fraction
    from types import ModuleType

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
TYPES = {"f64": (np.float64, 2.0**-52, 2.0**-1022), "f32": (np.float32, 2.0**-23, 2.0**-126)}
K_MIN = 16

@contextmanager
def fixture_random(seed: int) -> Iterator[ModuleType]:
    """Use a reproducible test sequence, restoring the caller's random state afterward.

    Fixture sampling is deterministic, never a source of security tokens or secrets.
    The module generator uses the same seeded algorithm as an isolated Random instance.
    """
    state = random.getstate()
    try:
        random.seed(seed)
        yield random
    finally:
        random.setstate(state)


# ---------------------------------------------------------------------------------------------
# Float part
# ---------------------------------------------------------------------------------------------

G = 9.80665
BASES: dict[str, list[list[float]]] = {
    "reynolds": [
        [998.2, 1.5, 0.05, 1.002e-3],
        [1.204, 10.0, 1.0, 1.825e-5],
        [1260.0, 0.01, 0.2, 1.41],
    ],
    "reynolds_kinematic": [[1.5, 0.05, 1.004e-6], [10.0, 1.0, 1.516e-5], [0.01, 0.2, 1.12e-3]],
    "mach": [[340.0, 343.2], [250.0, 295.1], [1.0e3, 1.48e3]],
    "froude": [[2.0, G, 0.5], [7.5, G, 12.0], [0.3, 1.62, 0.1]],
    "euler": [[2.5e4, 998.2, 1.5], [-3.0e2, 1.204, 10.0], [1.0e5, 1.0e3, 30.0]],
    "strouhal": [[20.0, 0.05, 5.0], [0.2, 10.0, 3.0], [1.5e3, 0.01, 40.0]],
    "knudsen": [[6.8e-8, 1.0e-6], [6.8e-8, 1.0], [1.0e-3, 1.0e-2]],
    "weber": [
        [998.2, 2.0, 1.0e-3, 0.0728],
        [1.204, 30.0, 2.0e-3, 0.0728],
        [13534.0, 0.5, 0.01, 0.485],
    ],
    "capillary": [[1.002e-3, 0.01, 0.0728], [1.41, 0.1, 0.063], [1.825e-5, 1.0, 0.02]],
    "bond": [[997.0, G, 2.0e-3, 0.0728], [-800.0, G, 0.01, 0.025], [13533.0, 1.62, 1.0e-3, 0.485]],
    "schmidt": [[1.516e-5, 2.0e-5], [1.004e-6, 1.0e-9], [1.12e-3, 5.0e-10]],
    "sherwood": [[0.01, 0.05, 2.0e-5], [1.0e-5, 0.02, 1.0e-9], [0.3, 1.0, 1.6e-5]],
    "lewis": [[2.2e-5, 2.0e-5], [1.43e-7, 1.0e-9], [1.0e-4, 4.0e-5]],
    "mass_peclet": [[1.0, 0.05, 2.0e-5], [0.01, 0.02, 1.0e-9], [5.0, 1.0, 1.6e-5]],
    "prandtl": [[4182.0, 1.002e-3, 0.598], [1007.0, 1.825e-5, 0.0257], [2000.0, 1.41, 0.286]],
    "nusselt": [[500.0, 0.05, 0.598], [10.0, 1.0, 0.0257], [2.0e4, 0.01, 0.6]],
    "biot": [[25.0, 0.01, 45.0], [500.0, 0.05, 0.6], [10.0, 0.002, 401.0]],
    "peclet": [[1.5, 0.05, 1.43e-7], [10.0, 1.0, 2.2e-5], [0.001, 0.1, 1.0e-4]],
    "stanton": [
        [500.0, 998.2, 1.5, 4182.0],
        [10.0, 1.204, 10.0, 1007.0],
        [2.0e4, 1.0e3, 2.0, 4.2e3],
    ],
    "fourier": [[1.43e-7, 60.0, 0.01], [2.2e-5, 3600.0, 0.5], [1.17e-4, 1.0, 0.002]],
    "grashof": [
        [G, 3.43e-3, 20.0, 1.0, 1.516e-5],
        [G, 2.07e-4, -5.0, 0.1, 1.004e-6],
        [G, 3.0e-3, 50.0, 0.01, 1.6e-5],
    ],
    "rayleigh": [
        [G, 3.43e-3, 20.0, 1.0, 1.516e-5, 2.2e-5],
        [G, 2.07e-4, -5.0, 0.1, 1.004e-6, 1.43e-7],
        [G, 3.0e-3, 50.0, 0.01, 1.6e-5, 2.3e-5],
    ],
    "richardson": [
        [G, 3.43e-3, 20.0, 1.0, 2.0],
        [G, 2.07e-4, -5.0, 0.1, 0.05],
        [G, 3.0e-3, 50.0, 10.0, 10.0],
    ],
    "eckert": [[100.0, 1007.0, 20.0], [1.5, 4182.0, -10.0], [600.0, 1004.0, 300.0]],
}


def x_value(function: str, a: list[float]) -> float | None:
    """Route X: the package fluids in float64 (None where it has no such form)."""
    c = core
    calls = {
        "reynolds": lambda: c.Reynolds(V=a[1], D=a[2], rho=a[0], mu=a[3]),
        "reynolds_kinematic": lambda: c.Reynolds(V=a[0], D=a[1], nu=a[2]),
        "mach": lambda: c.Mach(a[0], a[1]),
        "froude": lambda: c.Froude(a[0], a[2], g=a[1]),
        "euler": lambda: c.Euler(a[0], a[1], a[2]),
        "strouhal": lambda: c.Strouhal(a[0], a[1], a[2]),
        "knudsen": lambda: c.Knudsen(a[0], a[1]),
        "weber": lambda: c.Weber(a[1], a[2], a[0], a[3]),
        "capillary": lambda: c.Capillary(a[1], a[0], a[2]),
        "bond": lambda: c.Bond(a[0], 0.0, a[3], a[2]) if a[1] == G else None,
        "schmidt": lambda: c.Schmidt(a[1], nu=a[0]),
        "sherwood": lambda: c.Sherwood(a[0], a[1], a[2]),
        "lewis": lambda: c.Lewis(a[1], alpha=a[0]),
        "mass_peclet": lambda: c.Peclet_mass(a[0], a[1], a[2]),
        "prandtl": lambda: c.Prandtl(Cp=a[0], k=a[2], mu=a[1]),
        "nusselt": lambda: c.Nusselt(a[0], a[1], a[2]),
        "biot": lambda: c.Biot(a[0], a[1], a[2]),
        "peclet": lambda: c.Peclet_heat(a[0], a[1], alpha=a[2]),
        "stanton": lambda: c.Stanton(a[0], a[2], a[1], a[3]),
        "fourier": lambda: c.Fourier_heat(a[1], a[2], alpha=a[0]),
        "grashof": lambda: c.Grashof(a[3], a[1], a[2], 0.0, nu=a[4], g=a[0]),
        "rayleigh": lambda: c.Rayleigh(
            a[4] / a[5], c.Grashof(a[3], a[1], a[2], 0.0, nu=a[4], g=a[0])
        ),
        "richardson": lambda: c.Grashof(a[3], a[1], a[2], 0.0, nu=1.0, g=a[0])
        / c.Reynolds(V=a[4], D=a[3], nu=1.0) ** 2,
        "eckert": lambda: c.Eckert(a[0], a[1], a[2]),
    }
    try:
        with warnings.catch_warnings(), np.errstate(all="ignore"):
            warnings.simplefilter("ignore")
            v = calls[function]()
    except (ArithmeticError, ValueError, TypeError):
        return None
    return None if v is None else float(v)


class FloatFile:
    """The rows of one float fixture file."""

    def __init__(self, tname: str) -> None:
        """Start an empty file of the type tname."""
        self.tname = tname
        self.t, self.eps, self.tiny = TYPES[tname]
        self.rows: list[str] = []
        self.k_by_function: dict[str, int] = {}
        self.plain_rejects: dict[str, int] = {}
        self.pending: list[tuple] = []

    def exact(self, v: float) -> float:
        """Return the value nearest to v in the type."""
        with np.errstate(all="ignore"):
            return float(self.t(v))

    def oracle(self, function: str, a: list[float]) -> tuple[str | None, mpmath.mpf | None]:
        """Return (error, o) of the oracle, with the check of route S."""
        try:
            o = fo.number_o(function, a)
        except fo.InputError as e:
            return f"InvalidInput:{e}", None
        s = fo.number_s(function, a)
        with mpmath.workdps(60):
            if abs(o - s) > mpmath.mpf("1e-45") * abs(o):
                msg = f"route O and S differ: {function} {a}: {o} {s}"
                raise SystemExit(msg)
        return None, o

    def row(self, function: str, values: list[float], mono: str = "-", group: str = "-") -> None:
        """Queue one row (the arguments are rounded to the type first)."""
        a = [self.exact(v) for v in values]
        self.pending.append((function, a, mono, group))

    def finish(self) -> None:
        """Compute o, the bounds (k per function) and route X; write the rows in order."""
        worst: dict[str, float] = {}
        done = []
        for function, a, mono, group in self.pending:
            err, o = self.oracle(function, a)
            if err is None:
                of = float(o)
                _, num, den, root = fo.spec_of(function)
                by = {n[0]: v for n, v in zip(fo.spec_of(function)[0], a, strict=True)}
                nv = [by[n] for n in num]
                dv = [by[d] for d in den]
                y = mi.method(self.t, nv, dv, root)
                big = float(np.finfo(self.t).max)
                if abs(of) > big:
                    if math.isfinite(y):
                        msg = f"mirror finite where the oracle overflows: {function} {a}"
                        raise SystemExit(msg)
                    err = "NoValue"
                elif not math.isfinite(y):
                    msg = f"mirror overflows near the limit: {function} {a}"
                    raise SystemExit(msg)
                else:
                    unit = self.eps * abs(of) + self.tiny
                    worst[function] = max(worst.get(function, 0.0), abs(y - of) / unit)
                    p = mi.plain(self.t, nv, dv, root)
                    done.append((function, a, of, mono, group, p))
                    continue
            done.append((function, a, err, mono, group, None))
        for function, w in worst.items():
            k = K_MIN
            while k < 4 * w:
                k *= 2
            self.k_by_function[function] = k
        self.write_rows(done)

    def write_rows(self, done: list[tuple]) -> None:
        """Write evaluated rows with the bounds already computed by finish."""
        for function, a, val, mono, group, p in done:
            text = ",".join(repr(v) for v in a)
            if isinstance(val, str):
                self.rows.append(f"{function}\t{text}\t{val}\t-\t-\t-\t-\t-\t-")
                continue
            k = self.k_by_function[function]
            scale = abs(val)
            bound = k * (self.eps * scale + self.tiny)
            if not (math.isfinite(p) and abs(p - val) <= bound):
                self.plain_rejects[function] = self.plain_rejects.get(function, 0) + 1
            x = x_value(function, a)
            keep = x is not None and math.isfinite(x) and abs(x - val) <= 1e-9 * scale
            xs = repr(x) if keep else "-"
            self.rows.append(f"{function}\t{text}\t-\t{val!r}\t{scale!r}\t{k}\t{xs}\t{mono}\t{group}")


def hard_rows(f: FloatFile, function: str, base: list[float],
              rng: random.Random | ModuleType) -> None:
    """Rows whose plain form overflows or underflows in the type, while the value is moderate."""
    args, num, den, root = fo.spec_of(function)
    names = [a[0] for a in args]
    net = {n: num.count(n) - den.count(n) for n in names}
    lim = 120 if f.tname == "f32" else 1000
    found = {"over": 0, "under": 0}
    for _ in range(20000):
        if found["over"] >= 2 and found["under"] >= 2:
            break
        k = {n: rng.randint(-lim, lim) if net[n] else 0 for n in names}
        free = [n for n in names if net[n]]
        last = free[-1]
        rest = sum(net[n] * k[n] for n in free if n != last)
        if rest % net[last]:
            continue
        k[last] = -rest // net[last]
        if abs(k[last]) > lim:
            continue
        a = [math.ldexp(v, k[n]) for n, v in zip(names, base, strict=True)]
        if any(not math.isfinite(f.exact(v)) or abs(f.exact(v)) < f.tiny for v in a):
            continue
        by = {n: f.exact(v) for n, v in zip(names, a, strict=True)}
        p = mi.plain(f.t, [by[n] for n in num], [by[d] for d in den], root)
        kind = "over" if not math.isfinite(p) else "under" if p == 0.0 else None
        if kind and found[kind] < 2:
            found[kind] += 1
            f.row(function, a)


def float_rows(f: FloatFile) -> None:
    """All rows of the float part for one type."""
    with fixture_random(20261201) as rng:
        float_function_rows(f, rng)
    f.finish()


def float_function_rows(f: FloatFile, rng: random.Random | ModuleType) -> None:
    """Queue the float rows in function order using the supplied test sequence."""
    for function, bases in BASES.items():
        args, num, _, _ = fo.spec_of(function)
        names = [a[0] for a in args]
        for b in bases:
            f.row(function, b)
        # Route P: the first numerator factor grows in steps of 4 (the value rises).
        i = names.index(num[0])
        for s in range(-6, 7, 2):
            b = list(bases[0])
            b[i] = b[i] * 4.0**s
            f.row(function, b, "up", f"{function}-up")
        float_zero_row(f, function, bases[0], args, names, num)
        hard_rows(f, function, bases[0], rng)
        # An overflow of the value (NoValue) and a value below the smallest normal value.
        big = 2.0 ** (100 if f.tname == "f32" else 1000)
        b = list(bases[0])
        b[i] = b[i] * big
        if math.isfinite(f.exact(b[i])):
            f.row(function, b)
        for j, n in enumerate(names):
            if n in num and n != num[0]:
                b[j] = b[j] * big
                if math.isfinite(f.exact(b[j])):
                    f.row(function, list(b))
                break
        small = list(bases[0])
        small[i] = small[i] * 2.0 ** (-100 if f.tname == "f32" else -1000)
        if f.exact(small[i]) != 0.0:
            f.row(function, small)
        float_error_rows(f, function, bases[0], args)


def float_zero_row(f: FloatFile, function: str, base: list[float],
                   args: list[tuple[str, str]], names: list[str], num: list[str]) -> None:
    """Queue the first allowed zero numerator factor, if any."""
    # A zero factor gives exact 0 where the rule allows 0.
    for j, (_, rule) in enumerate(args):
        if rule in {"N", "S"} and names[j] in num:
            b = list(base)
            b[j] = 0.0
            f.row(function, b)
            break


def float_error_rows(f: FloatFile, function: str, base: list[float],
                     args: list[tuple[str, str]]) -> None:
    """Queue invalid arguments in signature order."""
    # Error rows, in the order of the signature.
    for j, (_, rule) in enumerate(args):
        bad = [math.nan, math.inf]
        bad += {"P": [0.0, -1.0], "N": [-1.0], "S": [-math.inf], "Z": [0.0]}[rule]
        for v in bad:
            b = list(base)
            b[j] = v
            f.row(function, b)


# ---------------------------------------------------------------------------------------------
# Exact part
# ---------------------------------------------------------------------------------------------

V = {
    "pressure": [1, -1, -2, 0, 0, 0, 0],
    "length": [0, 1, 0, 0, 0, 0, 0],
    "area": [0, 2, 0, 0, 0, 0, 0],
    "density": [1, -3, 0, 0, 0, 0, 0],
    "dynamic viscosity": [1, -1, -1, 0, 0, 0, 0],
    "speed": [0, 1, -1, 0, 0, 0, 0],
    "force": [1, 1, -2, 0, 0, 0, 0],
    "time": [0, 0, 1, 0, 0, 0, 0],
    "mass": [1, 0, 0, 0, 0, 0, 0],
    "acceleration": [0, 1, -2, 0, 0, 0, 0],
    "heat transfer coefficient": [1, 0, -3, 0, -1, 0, 0],
    "thermal conductivity": [1, 1, -3, 0, -1, 0, 0],
    "specific heat": [0, 2, -2, 0, -1, 0, 0],
    "expansion coefficient": [0, 0, 0, 0, -1, 0, 0],
    "temperature": [0, 0, 0, 0, 1, 0, 0],
    "kinematic viscosity": [0, 2, -1, 0, 0, 0, 0],
    "voltage": [1, 2, -3, -1, 0, 0, 0],
    "current": [0, 0, 0, 1, 0, 0, 0],
    "resistance": [1, 2, -3, -2, 0, 0, 0],
    "power": [1, 2, -3, 0, 0, 0, 0],
    "angle": [0, 0, 0, 0, 0, 0, 0],
    "amount": [0, 0, 0, 0, 0, 1, 0],
    "luminous intensity": [0, 0, 0, 0, 0, 0, 1],
    "molar mass": [1, 0, 0, 0, 0, -1, 0],
}


def named(*names: str) -> list[list[int]]:
    """Return the dimension vectors of named quantities."""
    return [V[n] for n in names]


def cases(rng: random.Random | ModuleType) -> list[tuple[str, list[list[int]]]]:
    """Return the dimension matrices of the exact rows (test problems, not data of a standard)."""
    out = [
        ("pipe flow", named("pressure", "length", "length", "density", "dynamic viscosity",
                            "speed", "length")),
        ("sphere drag", named("force", "length", "speed", "density", "dynamic viscosity")),
        ("pendulum", named("time", "length", "mass", "acceleration")),
        ("forced convection", named("heat transfer coefficient", "length", "thermal conductivity",
                                    "speed", "density", "dynamic viscosity", "specific heat")),
        ("free convection", named("heat transfer coefficient", "length", "thermal conductivity",
                                  "acceleration", "expansion coefficient", "temperature",
                                  "kinematic viscosity", "kinematic viscosity")),
        ("circuit", named("voltage", "current", "resistance", "power")),
        ("all base", [[1 if i == j else 0 for i in range(7)] for j in range(7)]
         + named("force", "molar mass")),
        ("angle", named("angle", "length", "speed", "time")),
        ("zero", named("angle", "angle", "angle")),
        ("one", named("speed")),
        ("one zero", named("angle")),
        ("half powers", named("area", "length", "time")),
        ("amount", named("amount", "mass", "molar mass", "luminous intensity")),
    ]
    for r, n in [(7, 16), (7, 9), (3, 12), (5, 16), (2, 16), (6, 7)]:
        basis = [[rng.randint(-2, 2) for _ in range(r)] for _ in range(7)]
        m = []
        for _ in range(n):
            c = [rng.randint(-2, 2) for _ in range(r)]
            col = [sum(b[i] * c[i] for i in range(r)) for b in basis]
            m.append([max(-16, min(16, x)) for x in col])
        out.append((f"random rank {r} n {n}", m))
    out.append(("edge 16", [[rng.choice([-16, 16, -15, 13, 0]) for _ in range(7)]
                            for _ in range(16)]))
    out.append(("full 16", [[rng.randint(-16, 16) for _ in range(7)] for _ in range(16)]))
    return out


def var_text(m: list[list[int]], extra: list[int] | None = None) -> str:
    """Return the args text of a matrix row: n, the exponents of each variable, then extra."""
    vals = [len(m)] + [e for d in m for e in d] + (extra or [])
    return ",".join(str(v) for v in vals)


def rat(x: Fraction) -> str:
    """Return the text of a rational: p or p/q."""
    return str(x.numerator) if x.denominator == 1 else f"{x.numerator}/{x.denominator}"


class ExactFile:
    """The rows of exact.tsv."""

    def __init__(self) -> None:
        """Start empty."""
        self.rows: list[str] = []
        self.big = 0

    def add(self, function: str, args: str, value: str | None, error: str | None = None,
            x: str | None = None) -> None:
        """Append one row."""
        if error:
            self.rows.append(f"{function}\t{args}\t{error}\t-\t-")
        else:
            self.rows.append(f"{function}\t{args}\t-\t{value}\t{x or '-'}")


def x_rank(m: list[list[int]]) -> str:
    """Route X: numpy.linalg.matrix_rank of the float matrix."""
    return str(int(np.linalg.matrix_rank(np.array(m, dtype=float).T)))


def x_nullity(m: list[list[int]]) -> str:
    """Route X: the number of columns of scipy.linalg.null_space."""
    return str(int(linalg.null_space(np.array(m, dtype=float).T).shape[1]))


def matrix_rows(e: ExactFile, m: list[list[int]], rng: random.Random | ModuleType) -> None:
    """Return the rows of rank, nullspace_basis, default_repeating and pi_groups for one matrix."""
    _a, pivots, big = fo.rref(m)
    e.big = max(e.big, big)
    r = len(pivots)
    if fo.rank_s(m) != r or fo.independent_columns_s(m)[1] != pivots:
        msg = f"route S rank or pivots differ: {m}"
        raise SystemExit(msg)
    e.add("rank", var_text(m), str(r), x=x_rank(m))
    ns = fo.nullspace_o(m)
    if ns != fo.nullspace_s(m):
        msg = f"route S nullspace differs: {m}"
        raise SystemExit(msg)
    k = len(m) - r
    for out_len in sorted({k, len(m)}):
        e.add("nullspace_basis", var_text(m, [out_len]),
              ",".join([str(k)] + [str(v) for vec in ns for v in vec]), x=x_nullity(m))
    if k > 0:
        e.add("nullspace_basis", var_text(m, [k - 1]), None, "InvalidInput:out")
    e.add("default_repeating", var_text(m, [r]), ",".join(str(v) for v in [r, *pivots]),
          x=x_rank(m))
    if r > 0:
        e.add("default_repeating", var_text(m, [r - 1]), None, "InvalidInput:out")
    sets = repeating_sets(m, pivots, rng)
    for rep in sets:
        groups = fo.pi_o(m, rep)
        if groups != fo.pi_s(m, rep):
            msg = f"route S pi groups differ: {m} {rep}"
            raise SystemExit(msg)
        text = ",".join([str(k)] + [rat(x) for g in groups for x in g])
        e.add("pi_groups", var_text(m, [len(rep), *rep, k]), text, x=x_nullity(m))
    pi_error_rows(e, m, pivots, k)


def repeating_sets(m: list[list[int]], pivots: list[int],
                   rng: random.Random | ModuleType) -> list[list[int]]:
    """Choose distinct independent repeating sets in deterministic shuffle order."""
    sets = [pivots]
    order = list(range(len(m)))
    for _ in range(3):
        rng.shuffle(order)
        cand = []
        for j in order:
            if fo.rank_o([m[c] for c in [*cand, j]]) == len(cand) + 1:
                cand.append(j)
        if cand not in sets:
            sets.append(cand)
    return sets


def pi_error_rows(e: ExactFile, m: list[list[int]], pivots: list[int], k: int) -> None:
    """Queue invalid repeating sets and short output buffers."""
    r = len(pivots)
    # Error rows of pi_groups: wrong count, a duplicate, out of range, dependent, out too short.
    if r > 0:
        e.add("pi_groups", var_text(m, [r - 1, *pivots[:-1], k]), None, "InvalidInput:repeating")
        e.add("pi_groups", var_text(m, [r, *pivots[:-1], len(m), k]), None,
              "InvalidInput:repeating")
        if r > 1:
            e.add("pi_groups", var_text(m, [r, pivots[0], *pivots[:-1], k]), None,
                  "InvalidInput:repeating")
        if k > 0:
            e.add("pi_groups", var_text(m, [r, *pivots, k - 1]), None, "InvalidInput:out")
        dep = [j for j in range(len(m)) if j not in pivots]
        for j in dep:
            trial = [*pivots[:-1], j]
            if fo.rank_o([m[c] for c in trial]) < r:
                e.add("pi_groups", var_text(m, [r, *trial, k]), None, "InvalidInput:repeating")
                break


def product_rows(e: ExactFile, m: list[list[int]], rng: random.Random | ModuleType) -> None:
    """Return the rows of product_dimension for one matrix."""
    for _ in range(2):
        ex = [rng.randint(-3, 3) for _ in m]
        e.add("product_dimension", var_text(m, ex), ",".join(str(v) for v in fo.product_o(m, ex)),
              x=",".join(str(int(v)) for v in np.array(m, dtype=np.int64).T @ np.array(ex)))
    ns = fo.nullspace_o(m)
    if ns:
        e.add("product_dimension", var_text(m, ns[0]), "0,0,0,0,0,0,0")
    e.add("product_dimension", var_text(m, [0] * (len(m) - 1)), None, "InvalidInput:exponents")


def exact_rows(e: ExactFile) -> None:
    """All rows of exact.tsv."""
    with fixture_random(7) as rng:
        exact_matrix_rows(e, rng)
    # Input errors of the variables (each matrix function).
    bad = [[], [V["length"]] * 17, [[17, 0, 0, 0, 0, 0, 0]], [[0, 0, 0, 0, 0, 0, -17]]]
    for m in bad:
        e.add("rank", var_text(m), None, "InvalidInput:vars")
        e.add("nullspace_basis", var_text(m, [16]), None, "InvalidInput:vars")
        e.add("default_repeating", var_text(m, [7]), None, "InvalidInput:vars")
        e.add("pi_groups", var_text(m, [0, 16]), None, "InvalidInput:vars")
        e.add("product_dimension", var_text(m, [1] * len(m)), None, "InvalidInput:vars")
    # Sixteen variables is the limit; exponents of 16 are allowed.
    m16 = [V["length"]] * 15 + [[16, -16, 16, -16, 16, -16, 16]]
    e.add("rank", var_text(m16), str(fo.rank_o(m16)), x=x_rank(m16))
    # An exponent of the product beyond i32: NoValue.
    m = named("length", "time")
    e.add("product_dimension", var_text(m, [2**40, 1]), None, "NoValue")
    e.add("product_dimension", var_text(m, [2**31 - 1, 0]), "0,2147483647,0,0,0,0,0")
    format_parse_rows(e)
    catalog_rows(e)


def exact_matrix_rows(e: ExactFile, rng: random.Random | ModuleType) -> None:
    """Queue each valid matrix and its products using one shared test sequence."""
    for _, m in cases(rng):
        fo.check_variables(m)
        matrix_rows(e, m, rng)
        product_rows(e, m, rng)


def format_parse_rows(e: ExactFile) -> None:
    """Return the rows of format_dimension and parse_dimension."""
    imax, imin = 2**31 - 1, -(2**31)
    dims = [
        [0] * 7, [1, -1, -2, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0], [1, 1, -3, 0, -1, 0, 0],
        [1, 2, -3, -2, 0, 0, 0], [0, 0, 0, 0, 0, 1, 0], [0, 0, 0, 0, 0, 0, 1],
        [2, -3, 4, -5, 6, -7, 8], [imax, imin, imax, imin, imax, imin, imax],
        [0, 0, 0, 0, -1, 0, 0],
    ]
    for d in dims:
        s = fo.format_o(d)
        n = len(s.encode("utf-8"))
        e.add("format_dimension", ",".join(str(v) for v in [*d, n]), s)
        e.add("format_dimension", ",".join(str(v) for v in [*d, 200]), s)
        e.add("format_dimension", ",".join(str(v) for v in [*d, n - 1]), None, "InvalidInput:buf")
        back = fo.parse_o(s)
        if back != d:
            msg = f"parse of format differs: {d} {s} {back}"
            raise SystemExit(msg)
        e.add("parse_dimension", s, ",".join(str(v) for v in d))
    texts = [
        "M*L^-1*T^-2", "M·L^2·T^-3", "L  T^-1", "L L L", "Theta^-1", "Θ", "L^+2 L^-2",
        "M^0", "J^000000003", "I^-1 I", "N^999999999", "L^2000000000 L^147483647",
        "L^2000000000 L^147483648", "", " ", "1", "1 L", "L^", "L^x", "Q", "m", "L^1.5", "L/T",
        "L^1234567890", "L^12345678901", "L^--1", "T^٣",
    ]
    for t in texts:
        try:
            d = fo.parse_o(t)
        except fo.InputError:
            e.add("parse_dimension", t, None, "InvalidInput:text")
            continue
        except OverflowError:
            e.add("parse_dimension", t, None, "NoValue")
            continue
        e.add("parse_dimension", t, ",".join(str(v) for v in d))


def catalog_rows(e: ExactFile) -> None:
    """Return the rows of catalog and find."""
    for i, entry in enumerate(fo.CATALOG):
        if not fo.catalog_dimensionless(entry) or not fo.catalog_matches_numbers(entry):
            msg = f"catalog entry is not consistent: {entry[0]}"
            raise SystemExit(msg)
        e.add("catalog", str(i), fo.catalog_line(entry))
        e.add("find", entry[0], entry[2])
    for s in ["Xx", "re", "RE", "St ", "", "Pe_M"]:
        e.add("find", s, None, "InvalidInput:symbol")


# ---------------------------------------------------------------------------------------------
# Files
# ---------------------------------------------------------------------------------------------

COLUMNS = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"


def versions() -> str:
    """Return the version text of the header."""
    py = ".".join(str(v) for v in sys.version_info[:3])
    return (f"python {py}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
            f"scipy {scipy.__version__}; fluids {fluids.__version__}")


def float_header(f: FloatFile, date: str) -> list[str]:
    """Return the header lines of a float file."""
    ks = ", ".join(f"{n} {k}" for n, k in f.k_by_function.items())
    pr = ", ".join(f"{n} {c}" for n, c in f.plain_rejects.items()) or "none"
    eps = "2^-52" if f.tname == "f64" else "2^-23"
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions()}",
        (f"# type: {'float64' if f.tname == 'f64' else 'float32'}; args: the arguments as exact "
        "values of the type, comma-separated, in the order of the signature"),
        ("# route O: o = mpmath at 60 digits of the defining product of powers "
        "(tools/oracle/formulas.py), rounded to f64; route S: exp of the sum of the logarithms "
        "at 100 digits agrees within 1e-45 relative"),
        (f"# bound: |y - o| <= k * (eps * scale + tiny); eps = {eps}; tiny = the smallest normal "
        "value of the type; scale = |o|"),
        ("# k: the smallest power of two at least 4 times the largest error of the float mirror "
        "of the scaled method (tools/oracle/mirror.py) over the rows of one function, at least 16"),
        ("# route X: x = the Python package fluids (fluids.core) in float64 where it is within "
        "1e-9 * scale of o; check |y - x| <= bound + |x - o|"),
        ("# route P: mono up over the rows of one group in file order: no step down larger "
        "than 2 * bound"),
        "# error: NoValue (the value is not finite in the type) or InvalidInput:<argument name>",
        f"# k by function: {ks}",
        f"# rows that reject the plain form: {pr}",
    ]


def exact_header(e: ExactFile, date: str) -> list[str]:
    """Return the header lines of exact.tsv."""
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions()}",
        "# exact results; args and value in the layout of PLAN.md, section 'Fixture layout'",
        ("# route O: Gauss-Jordan over Python Fraction (tools/oracle/formulas.py); route S: "
        "Bareiss determinants, greedy column bases and Cramer's rule agree exactly"),
        ("# route X: x = numpy.linalg.matrix_rank (rank, default_repeating) or the column count "
        "of scipy.linalg.null_space (nullspace_basis, pi_groups) or a numpy int64 product "
        "(product_dimension); the value equals x or starts with x followed by a comma"),
        "# error: NoValue or InvalidInput:<argument name>",
        (f"# largest |numerator| or denominator during the eliminations: {e.big} "
        "(the no-overflow bound of PLAN.md is 2^38)"),
    ]


def write(path: pathlib.Path, header: list[str], columns: str, rows: list[str]) -> None:
    """Write one fixture file."""
    text = "\n".join([*header, columns, *rows]) + "\n"
    path.write_text(text, encoding="utf-8")


def main() -> int:
    """Generate every fixture file and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    files = {}
    for tname, name in [("f64", "values.tsv"), ("f32", "values_f32.tsv")]:
        f = FloatFile(tname)
        float_rows(f)
        write(FIX / name, float_header(f, date), COLUMNS, f.rows)
        files[name] = len(f.rows)
    e = ExactFile()
    exact_rows(e)
    if e.big >= 2**38:
        msg = f"an elimination exceeds the bound: {e.big}"
        raise SystemExit(msg)
    write(FIX / "exact.tsv", exact_header(e, date), "function\targs\terror\tvalue\tx", e.rows)
    files["exact.tsv"] = len(e.rows)
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for name, n in files.items():
        lines.append(f"{hashlib.sha256((FIX / name).read_bytes()).hexdigest()} {n} "
                     f"tests/fixtures/{name}")
    for src in ["formulas.py", "mirror.py", "gen_fixtures.py"]:
        path = ROOT / "tools" / "oracle" / src
        lines.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()} 0 tools/oracle/{src}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    for name, n in files.items():
        print(f"{name}: {n} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
