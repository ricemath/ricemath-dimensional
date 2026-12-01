"""Float mirror (numpy scalars) of the method of the crate, and the plain form the fixtures reject.

The method (design point G5 of PLAN.md, `src/scaled.rs`): keep the product as a mantissa m in
[0.5, 1) and a binary exponent e. Start m = 1, e = 0. For each numerator factor x in order:
(fx, ex) = frexp(x); m = m * fx; (m, em) = frexp(m); e += ex + em. For each denominator factor
x in order: (fx, ex) = frexp(x); m = m / fx; (m, em) = frexp(m); e += em - ex. Then the value is
ldexp(m, e). The square root form makes e even (m = 2 m, e = e - 1 when e is odd) and gives
ldexp(sqrt(m), e / 2). No intermediate value can overflow or underflow.

The plain form multiplies the numerator factors in order and divides by the denominator factors
in order (and takes sqrt last). It overflows or underflows for large or small factors.

This file is not code under test.
"""

from __future__ import annotations

import numpy as np


def scaled(t: type, num: list[float], den: list[float]) -> tuple[np.floating, int]:
    """Return (m, e) of the method in the type t."""
    m = t(1.0)
    e = 0
    for x in num:
        fx, ex = np.frexp(t(x))
        m, em = np.frexp(t(m * fx))
        e += int(ex) + int(em)
    for x in den:
        fx, ex = np.frexp(t(x))
        m, em = np.frexp(t(m / fx))
        e += int(em) - int(ex)
    return t(m), e


def method(t: type, num: list[float], den: list[float], root: int) -> float:
    """Return the value of the method in the type t, as a Python float (inf on overflow)."""
    with np.errstate(all="ignore"):
        m, e = scaled(t, num, den)
        if root == 2:
            if e % 2:
                m, e = t(m * t(2.0)), e - 1
            return float(np.ldexp(t(np.sqrt(m)), e // 2))
        return float(np.ldexp(m, e))


def plain(t: type, num: list[float], den: list[float], root: int) -> float:
    """Return the plain form in the type t."""
    with np.errstate(all="ignore"):
        p = t(1.0)
        for x in num:
            p = t(p * t(x))
        for x in den:
            p = t(p / t(x))
        if root == 2:
            p = t(np.sqrt(p))
        return float(p)
