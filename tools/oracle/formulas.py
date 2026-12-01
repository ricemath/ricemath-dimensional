"""Oracle of ricemath-dimensional: the input rules, route O and route S of every function.

Exact part (dimension matrices): route O is Gauss-Jordan elimination over Python `Fraction`
(the reduced row echelon form, RREF); route S is an independent integer route: ranks and
pivot columns by fraction-free (Bareiss) determinants, and the solutions by Cramer's rule.

Float part (named dimensionless numbers): route O is the defining product of powers in mpmath
at 60 digits; route S is exp(sum e ln|x|) with the sign, in mpmath at 100 digits.

This file shares no code with the crate. It is not code under test.
"""

from __future__ import annotations

import itertools
import math
from fractions import Fraction

import mpmath

BASE = 7
SYMBOLS = ["M", "L", "T", "I", "Θ", "N", "J"]
MAX_VARIABLES = 16
MAX_EXPONENT = 16

# ---------------------------------------------------------------------------------------------
# Exact part
# ---------------------------------------------------------------------------------------------


class InputError(Exception):
    """An input rule of the crate fails; the argument name is the message."""


def check_variables(variables: list[list[int]]) -> None:
    """Input rule of every matrix function: 1 to 16 variables, |exponent| <= 16."""
    if not variables or len(variables) > MAX_VARIABLES:
        msg = "vars"
        raise InputError(msg)
    for d in variables:
        if len(d) != BASE or any(abs(e) > MAX_EXPONENT for e in d):
            msg = "vars"
            raise InputError(msg)


def matrix_of(variables: list[list[int]]) -> list[list[Fraction]]:
    """Return the 7 x n dimension matrix: column j is the exponent vector of variable j."""
    return [[Fraction(v[i]) for v in variables] for i in range(BASE)]


def rref(variables: list[list[int]]) -> tuple[list[list[Fraction]], list[int], int]:
    """Route O: Gauss-Jordan RREF; return the matrix, the pivot columns and the largest size.

    The largest size is the largest |numerator| or |denominator| of any entry during the
    elimination (the generator checks it against the no-overflow bound of PLAN.md).
    """
    a = matrix_of(variables)
    n = len(variables)
    pivots: list[int] = []
    big = 0
    r = 0
    for c in range(n):
        p = next((i for i in range(r, BASE) if a[i][c] != 0), None)
        if p is None:
            continue
        a[r], a[p] = a[p], a[r]
        pv = a[r][c]
        a[r] = [x / pv for x in a[r]]
        for i in range(BASE):
            if i != r and a[i][c] != 0:
                f = a[i][c]
                a[i] = [x - f * y for x, y in zip(a[i], a[r], strict=True)]
        for row in a:
            for x in row:
                big = max(big, abs(x.numerator), x.denominator)
        pivots.append(c)
        r += 1
        if r == BASE:
            break
    return a, pivots, big


def rank_o(variables: list[list[int]]) -> int:
    """Route O of rank."""
    return len(rref(variables)[1])


def primitive(v: list[Fraction]) -> list[int]:
    """Scale a rational vector to coprime integers (multiply by the lcm of the denominators)."""
    lcm = 1
    for x in v:
        lcm = lcm * x.denominator // math.gcd(lcm, x.denominator)
    ints = [int(x * lcm) for x in v]
    g = 0
    for x in ints:
        g = math.gcd(g, x)
    return [x // g for x in ints] if g else ints


def nullspace_o(variables: list[list[int]]) -> list[list[int]]:
    """Route O of nullspace_basis: one primitive integer vector per free column, in order."""
    a, pivots, _ = rref(variables)
    n = len(variables)
    out = []
    for j in range(n):
        if j in pivots:
            continue
        v = [Fraction(0)] * n
        v[j] = Fraction(1)
        for r, p in enumerate(pivots):
            v[p] = -a[r][j]
        out.append(primitive(v))
    return out


def check_repeating(variables: list[list[int]], repeating: list[int], rank: int) -> None:
    """Input rule of pi_groups: distinct indices < n, count = rank, independent."""
    n = len(variables)
    if any(i < 0 or i >= n for i in repeating) or len(set(repeating)) != len(repeating):
        msg = "repeating"
        raise InputError(msg)
    if len(repeating) != rank:
        msg = "repeating"
        raise InputError(msg)
    if rank_o([variables[i] for i in repeating]) != rank:
        msg = "repeating"
        raise InputError(msg)


def pi_o(variables: list[list[int]], repeating: list[int]) -> list[list[Fraction]]:
    """Route O of pi_groups: RREF of the repeating columns first, then the others."""
    rank = rank_o(variables)
    check_repeating(variables, repeating, rank)
    n = len(variables)
    others = [j for j in range(n) if j not in repeating]
    order = list(repeating) + others
    a, pivots, _ = rref([variables[j] for j in order])
    if pivots != list(range(rank)):
        msg = "repeating columns are not the pivots"
        raise AssertionError(msg)
    out = []
    for pos, q in enumerate(others, start=rank):
        v = [Fraction(0)] * n
        v[q] = Fraction(1)
        for r, j in enumerate(repeating):
            v[j] = -a[r][pos]
        out.append(v)
    return out


def product_o(variables: list[list[int]], exponents: list[int]) -> list[int]:
    """Route O of product_dimension: the exponents of the product of powers."""
    if len(exponents) != len(variables):
        msg = "exponents"
        raise InputError(msg)
    return [sum(e * v[i] for v, e in zip(variables, exponents, strict=True)) for i in range(BASE)]


# Route S: integer determinants (Bareiss), greedy column bases and Cramer's rule.


def det(m: list[list[int]]) -> int:
    """Return the determinant of a square integer matrix by fraction-free Bareiss elimination."""
    a = [row[:] for row in m]
    n = len(a)
    if n == 0:
        return 1
    sign, prev = 1, 1
    for k in range(n - 1):
        if a[k][k] == 0:
            swap = next((i for i in range(k + 1, n) if a[i][k] != 0), None)
            if swap is None:
                return 0
            a[k], a[swap] = a[swap], a[k]
            sign = -sign
        for i in range(k + 1, n):
            for j in range(k + 1, n):
                a[i][j] = (a[i][j] * a[k][k] - a[i][k] * a[k][j]) // prev
        prev = a[k][k]
    return sign * a[n - 1][n - 1]


def column_rank_s(cols: list[list[int]]) -> tuple[int, list[int]]:
    """Route S: the rank, and the rows of a nonzero maximal minor (greedy over row subsets)."""
    best: tuple[int, list[int]] = (0, [])
    for size in range(min(len(cols), BASE), 0, -1):
        for rows in itertools.combinations(range(BASE), size):
            for cset in itertools.combinations(range(len(cols)), size):
                if det([[cols[c][r] for c in cset] for r in rows]) != 0:
                    return size, list(rows)
    return best


def rank_s(variables: list[list[int]]) -> int:
    """Route S of rank: the size of the largest nonzero minor."""
    return independent_columns_s(variables)[0]


def independent_columns_s(variables: list[list[int]]) -> tuple[int, list[int]]:
    """Route S: the greedy basis of columns in index order (the pivot columns), by minors."""
    basis: list[int] = []
    for j in range(len(variables)):
        trial = [*basis, j]
        if column_rank_s([variables[c] for c in trial])[0] == len(trial):
            basis = trial
    return len(basis), basis


def solve_cramer(cols: list[list[int]], rows: list[int], rhs: list[int]) -> list[Fraction]:
    """Solve sum_j x_j cols[j][rows] = rhs[rows] by Cramer's rule (square, nonsingular)."""
    a = [[cols[c][r] for c in range(len(cols))] for r in rows]
    b = [rhs[r] for r in rows]
    d = det(a)
    out = []
    for j in range(len(cols)):
        aj = [[*row[:j], b[i], *row[j + 1:]] for i, row in enumerate(a)]
        out.append(Fraction(det(aj), d))
    return out


def nullspace_s(variables: list[list[int]]) -> list[list[int]]:
    """Route S of nullspace_basis: Cramer's rule on the greedy basis, then the same scaling."""
    rank, basis = independent_columns_s(variables)
    n = len(variables)
    out = []
    rows = column_rank_s([variables[c] for c in basis])[1] if rank else []
    for j in range(n):
        if j in basis:
            continue
        v = [Fraction(0)] * n
        v[j] = Fraction(1)
        if rank:
            x = solve_cramer([variables[c] for c in basis], rows, [-e for e in variables[j]])
            for c, xc in zip(basis, x, strict=True):
                v[c] = xc
        out.append(primitive(v))
    return out


def pi_s(variables: list[list[int]], repeating: list[int]) -> list[list[Fraction]]:
    """Route S of pi_groups: Cramer's rule on the repeating columns."""
    n = len(variables)
    rcols = [variables[j] for j in repeating]
    rank = len(repeating)
    rows = column_rank_s(rcols)[1] if rank else []
    out = []
    for q in range(n):
        if q in repeating:
            continue
        v = [Fraction(0)] * n
        v[q] = Fraction(1)
        if rank:
            x = solve_cramer(rcols, rows, [-e for e in variables[q]])
            for j, xj in zip(repeating, x, strict=True):
                v[j] = xj
        out.append(v)
    return out


# Dimension notation.

ALIASES = {"Theta": "Θ"}


def format_o(d: list[int]) -> str:
    """Route O of format_dimension."""
    parts = []
    for s, e in zip(SYMBOLS, d, strict=True):
        if e == 1:
            parts.append(s)
        elif e != 0:
            parts.append(f"{s}^{e}")
    return " ".join(parts) if parts else "1"


def parse_o(text: str) -> list[int]:
    """Route O of parse_dimension (the grammar of PLAN.md, design point G7)."""
    tokens = [t for t in text.replace("*", " ").replace("·", " ").split(" ") if t]
    if not tokens:
        msg = "text"
        raise InputError(msg)
    if tokens == ["1"]:
        return [0] * BASE
    d = [0] * BASE
    for t in tokens:
        sym, caret, exp = t.partition("^")
        sym = ALIASES.get(sym, sym)
        if sym not in SYMBOLS:
            msg = "text"
            raise InputError(msg)
        if caret:
            body = exp[1:] if exp[:1] in {"+", "-"} else exp
            if not body.isascii() or not body.isdigit():
                msg = "text"
                raise InputError(msg)
            e = int(exp)
            if not -(2**31) <= e <= 2**31 - 1:
                msg = "text"
                raise InputError(msg)
        else:
            e = 1
        i = SYMBOLS.index(sym)
        d[i] += e
        if not -(2**31) <= d[i] <= 2**31 - 1:
            raise OverflowError
    return d


# ---------------------------------------------------------------------------------------------
# Float part: the named numbers. Rules: P finite and > 0, N finite and >= 0, S finite,
# Z finite and not 0. num and den are the argument names in the order of the method.
# ---------------------------------------------------------------------------------------------

NUMBERS: dict[str, dict] = {
    "reynolds": {"args": "rho P, v N, l P, mu P", "num": "rho v l", "den": "mu", "root": 1},
    "reynolds_kinematic": {"args": "v N, l P, nu P", "num": "v l", "den": "nu", "root": 1},
    "mach": {"args": "v N, c P", "num": "v", "den": "c", "root": 1},
    "froude": {"args": "v N, g P, l P", "num": "v v", "den": "g l", "root": 2},
    "euler": {"args": "dp S, rho P, v P", "num": "dp", "den": "rho v v", "root": 1},
    "strouhal": {"args": "f N, l P, v P", "num": "f l", "den": "v", "root": 1},
    "knudsen": {"args": "lambda P, l P", "num": "lambda", "den": "l", "root": 1},
    "weber": {"args": "rho P, v N, l P, sigma P", "num": "rho v v l", "den": "sigma", "root": 1},
    "capillary": {"args": "mu P, v N, sigma P", "num": "mu v", "den": "sigma", "root": 1},
    "bond": {"args": "drho S, g P, l P, sigma P", "num": "drho g l l", "den": "sigma", "root": 1},
    "schmidt": {"args": "nu P, d P", "num": "nu", "den": "d", "root": 1},
    "sherwood": {"args": "hm N, l P, d P", "num": "hm l", "den": "d", "root": 1},
    "lewis": {"args": "alpha P, d P", "num": "alpha", "den": "d", "root": 1},
    "mass_peclet": {"args": "v N, l P, d P", "num": "v l", "den": "d", "root": 1},
    "prandtl": {"args": "cp P, mu P, k P", "num": "cp mu", "den": "k", "root": 1},
    "nusselt": {"args": "h N, l P, k P", "num": "h l", "den": "k", "root": 1},
    "biot": {"args": "h N, l P, k P", "num": "h l", "den": "k", "root": 1},
    "peclet": {"args": "v N, l P, alpha P", "num": "v l", "den": "alpha", "root": 1},
    "stanton": {"args": "h N, rho P, v P, cp P", "num": "h", "den": "rho v cp", "root": 1},
    "fourier": {"args": "alpha P, t N, l P", "num": "alpha t", "den": "l l", "root": 1},
    "grashof": {
        "args": "g P, beta S, dt S, l P, nu P",
        "num": "g beta dt l l l",
        "den": "nu nu",
        "root": 1,
    },
    "rayleigh": {
        "args": "g P, beta S, dt S, l P, nu P, alpha P",
        "num": "g beta dt l l l",
        "den": "nu alpha",
        "root": 1,
    },
    "richardson": {
        "args": "g P, beta S, dt S, l P, v P",
        "num": "g beta dt l",
        "den": "v v",
        "root": 1,
    },
    "eckert": {"args": "v N, cp P, dt Z", "num": "v v", "den": "cp dt", "root": 1},
}


def spec_of(function: str) -> tuple[list[tuple[str, str]], list[str], list[str], int]:
    """Return (arguments with rules, numerator names, denominator names, root)."""
    s = NUMBERS[function]
    args = [tuple(a.split()) for a in s["args"].split(", ")]
    return args, s["num"].split(), s["den"].split(), s["root"]


def check_number(function: str, values: list[float]) -> None:
    """Check the input rules, in the order of the signature."""
    args, _, _, _ = spec_of(function)
    for (name, rule), v in zip(args, values, strict=True):
        ok = math.isfinite(v)
        if rule == "P":
            ok = ok and v > 0
        elif rule == "N":
            ok = ok and v >= 0
        elif rule == "Z":
            ok = ok and v != 0
        if not ok:
            raise InputError(name)


def number_o(function: str, values: list[float]) -> mpmath.mpf:
    """Route O: the defining product at 60 digits (the arguments are exact binary values)."""
    check_number(function, values)
    args, num, den, root = spec_of(function)
    by = {a[0]: mpmath.mpf(v) for a, v in zip(args, values, strict=True)}
    with mpmath.workdps(60):
        p = mpmath.mpf(1)
        for n in num:
            p *= by[n]
        for d in den:
            p /= by[d]
        return mpmath.sqrt(p) if root == 2 else p


def number_s(function: str, values: list[float]) -> mpmath.mpf:
    """Route S: exp of the sum of the logarithms, with the sign, at 100 digits."""
    args, num, den, root = spec_of(function)
    by = {a[0]: mpmath.mpf(v) for a, v in zip(args, values, strict=True)}
    with mpmath.workdps(100):
        terms = [(by[n], 1) for n in num] + [(by[d], -1) for d in den]
        if any(t == 0 for t, _ in terms):
            return mpmath.mpf(0)
        sign = 1
        total = mpmath.mpf(0)
        for t, e in terms:
            if t < 0:
                sign = -sign
            total += e * mpmath.log(abs(t))
        return sign * mpmath.exp(total / root)


# ---------------------------------------------------------------------------------------------
# The catalog: symbol, name, function, definition, denominator of the exponents, factors
# (name, dimension, exponent numerator). The number = product of factor^(exponent/denominator).
# ---------------------------------------------------------------------------------------------

D = {
    "density": [1, -3, 0, 0, 0, 0, 0],
    "speed": [0, 1, -1, 0, 0, 0, 0],
    "length": [0, 1, 0, 0, 0, 0, 0],
    "dynamic viscosity": [1, -1, -1, 0, 0, 0, 0],
    "kinematic viscosity": [0, 2, -1, 0, 0, 0, 0],
    "acceleration": [0, 1, -2, 0, 0, 0, 0],
    "pressure": [1, -1, -2, 0, 0, 0, 0],
    "frequency": [0, 0, -1, 0, 0, 0, 0],
    "surface tension": [1, 0, -2, 0, 0, 0, 0],
    "diffusivity": [0, 2, -1, 0, 0, 0, 0],
    "specific heat": [0, 2, -2, 0, -1, 0, 0],
    "thermal conductivity": [1, 1, -3, 0, -1, 0, 0],
    "heat transfer coefficient": [1, 0, -3, 0, -1, 0, 0],
    "time": [0, 0, 1, 0, 0, 0, 0],
    "expansion coefficient": [0, 0, 0, 0, -1, 0, 0],
    "temperature": [0, 0, 0, 0, 1, 0, 0],
}

CATALOG = [
    ("Re", "Reynolds number", "reynolds", "rho v l / mu", 1,
     [("rho", "density", 1), ("v", "speed", 1), ("l", "length", 1),
      ("mu", "dynamic viscosity", -1)]),
    ("Ma", "Mach number", "mach", "v / c", 1, [("v", "speed", 1), ("c", "speed", -1)]),
    ("Fr", "Froude number", "froude", "v / sqrt(g l)", 2,
     [("v", "speed", 2), ("g", "acceleration", -1), ("l", "length", -1)]),
    ("Eu", "Euler number", "euler", "dp / (rho v^2)", 1,
     [("dp", "pressure", 1), ("rho", "density", -1), ("v", "speed", -2)]),
    ("Sr", "Strouhal number", "strouhal", "f l / v", 1,
     [("f", "frequency", 1), ("l", "length", 1), ("v", "speed", -1)]),
    ("Kn", "Knudsen number", "knudsen", "lambda / l", 1,
     [("lambda", "length", 1), ("l", "length", -1)]),
    ("We", "Weber number", "weber", "rho v^2 l / sigma", 1,
     [("rho", "density", 1), ("v", "speed", 2), ("l", "length", 1),
      ("sigma", "surface tension", -1)]),
    ("Ca", "capillary number", "capillary", "mu v / sigma", 1,
     [("mu", "dynamic viscosity", 1), ("v", "speed", 1), ("sigma", "surface tension", -1)]),
    ("Bo", "Bond number", "bond", "drho g l^2 / sigma", 1,
     [("drho", "density", 1), ("g", "acceleration", 1), ("l", "length", 2),
      ("sigma", "surface tension", -1)]),
    ("Sc", "Schmidt number", "schmidt", "nu / d", 1,
     [("nu", "kinematic viscosity", 1), ("d", "diffusivity", -1)]),
    ("Sh", "Sherwood number", "sherwood", "hm l / d", 1,
     [("hm", "speed", 1), ("l", "length", 1), ("d", "diffusivity", -1)]),
    ("Le", "Lewis number", "lewis", "alpha / d", 1,
     [("alpha", "diffusivity", 1), ("d", "diffusivity", -1)]),
    ("Pe_m", "mass transfer Peclet number", "mass_peclet", "v l / d", 1,
     [("v", "speed", 1), ("l", "length", 1), ("d", "diffusivity", -1)]),
    ("Pr", "Prandtl number", "prandtl", "cp mu / k", 1,
     [("cp", "specific heat", 1), ("mu", "dynamic viscosity", 1),
      ("k", "thermal conductivity", -1)]),
    ("Nu", "Nusselt number", "nusselt", "h l / k", 1,
     [("h", "heat transfer coefficient", 1), ("l", "length", 1),
      ("k", "thermal conductivity", -1)]),
    ("Bi", "Biot number", "biot", "h l / k", 1,
     [("h", "heat transfer coefficient", 1), ("l", "length", 1),
      ("k", "thermal conductivity", -1)]),
    ("Pe", "heat transfer Peclet number", "peclet", "v l / alpha", 1,
     [("v", "speed", 1), ("l", "length", 1), ("alpha", "diffusivity", -1)]),
    ("St", "Stanton number", "stanton", "h / (rho v cp)", 1,
     [("h", "heat transfer coefficient", 1), ("rho", "density", -1), ("v", "speed", -1),
      ("cp", "specific heat", -1)]),
    ("Fo", "Fourier number", "fourier", "alpha t / l^2", 1,
     [("alpha", "diffusivity", 1), ("t", "time", 1), ("l", "length", -2)]),
    ("Gr", "Grashof number", "grashof", "g beta dt l^3 / nu^2", 1,
     [("g", "acceleration", 1), ("beta", "expansion coefficient", 1), ("dt", "temperature", 1),
      ("l", "length", 3), ("nu", "kinematic viscosity", -2)]),
    ("Ra", "Rayleigh number", "rayleigh", "g beta dt l^3 / (nu alpha)", 1,
     [("g", "acceleration", 1), ("beta", "expansion coefficient", 1), ("dt", "temperature", 1),
      ("l", "length", 3), ("nu", "kinematic viscosity", -1), ("alpha", "diffusivity", -1)]),
    ("Ri", "Richardson number", "richardson", "g beta dt l / v^2", 1,
     [("g", "acceleration", 1), ("beta", "expansion coefficient", 1), ("dt", "temperature", 1),
      ("l", "length", 1), ("v", "speed", -2)]),
    ("Ec", "Eckert number", "eckert", "v^2 / (cp dt)", 1,
     [("v", "speed", 2), ("cp", "specific heat", -1), ("dt", "temperature", -1)]),
]


def catalog_line(entry: tuple) -> str:
    """Return the fixture text of one catalog entry (layout: PLAN.md, section Fixture layout)."""
    symbol, name, function, definition, den, factors = entry
    fs = ";".join(
        f"{n}:{e}:{','.join(str(x) for x in D[kind])}" for n, kind, e in factors
    )
    return f"{symbol}|{name}|{function}|{definition}|{den}|{fs}"


def catalog_dimensionless(entry: tuple) -> bool:
    """Route S of the catalog: the product of the factor dimensions is dimensionless."""
    total = [0] * BASE
    for _, kind, e in entry[5]:
        total = [t + e * x for t, x in zip(total, D[kind], strict=True)]
    return total == [0] * BASE


def catalog_matches_numbers(entry: tuple) -> bool:
    """Route S of the catalog: the factors are the arguments of the function and their powers."""
    _, _, function, _, den, factors = entry
    _, num, dn, root = spec_of(function)
    want: dict[str, int] = {}
    for n in num:
        want[n] = want.get(n, 0) + 1
    for n in dn:
        want[n] = want.get(n, 0) - 1
    got = {n: e for n, _, e in factors}
    return root == den and want == got
