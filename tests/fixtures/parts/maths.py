"""Python's math module, in helpers, imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the same
calls on what spidder compiled, and requires the same answers, or the same
exception with the same message. Plain Python: nothing here imports spidder.
All three ways to import are used: the module, a name from it, and aliases.
"""

import math
import math as m
from math import comb, e, factorial, gcd, inf, isclose, lcm, nan, perm, pi, sqrt, tau
from math import log as ln

TWO_PI = 2 * math.pi


def constants():
    return [pi, e, tau, math.pi, m.e, TWO_PI, str(inf), str(-math.inf), str(nan), str(m.nan)]


def shown(x):
    return str(x)


def in_list(x):
    return str([x, 1.5])


def in_fstring(x):
    return f"{x} and {x!r}"


def ceil(x):
    return math.ceil(x)


def floor(x):
    return math.floor(x)


def trunc(x):
    return math.trunc(x)


def fabs(x):
    return m.fabs(x)


def copysign(x, y):
    return math.copysign(x, y)


def fmod(x, y):
    return math.fmod(x, y)


def isfinite(x):
    return math.isfinite(x)


def isinf(x):
    return math.isinf(x)


def isnan(x):
    return math.isnan(x)


def close(a, b):
    return isclose(a, b)


def close_within(a, b, rel, absolute):
    return math.isclose(a, b, rel_tol=rel, abs_tol=absolute)


def gcd_of(a, b, c):
    return gcd(a, b, c)


def gcd_none():
    return [gcd(), lcm(), m.gcd(7)]


def lcm_of(a, b):
    return lcm(a, b)


def fact(n):
    return factorial(n)


def choose(n, k):
    return comb(n, k)


def arrange(n, k):
    return perm(n, k)


def arrange_all(n):
    return perm(n)


def isqrt(n):
    return math.isqrt(n)


def product(items):
    return math.prod(items)


def product_from(items, start):
    return math.prod(items, start=start)


def hypot(a, b, c):
    return math.hypot(a, b, c)


def hypot_none():
    return math.hypot()


def dist(p, q):
    return math.dist(p, q)


def root(x):
    return sqrt(x)


def cbrt(x):
    return math.cbrt(x)


def exp(x):
    return math.exp(x)


def exp2(x):
    return math.exp2(x)


def expm1(x):
    return math.expm1(x)


def log(x):
    return ln(x)


def log_base(x, base):
    return math.log(x, base)


def log2(x):
    return math.log2(x)


def log10(x):
    return m.log10(x)


def log1p(x):
    return math.log1p(x)


def power(x, y):
    return math.pow(x, y)


def sin(x):
    return math.sin(x)


def cos(x):
    return math.cos(x)


def tan(x):
    return math.tan(x)


def asin(x):
    return math.asin(x)


def acos(x):
    return math.acos(x)


def atan(x):
    return math.atan(x)


def atan2(y, x):
    return math.atan2(y, x)


def sinh(x):
    return math.sinh(x)


def cosh(x):
    return math.cosh(x)


def tanh(x):
    return math.tanh(x)


def asinh(x):
    return math.asinh(x)


def acosh(x):
    return math.acosh(x)


def atanh(x):
    return math.atanh(x)


def degrees(x):
    return math.degrees(x)


def radians(x):
    return math.radians(x)


def disc(r):
    """A helper as an app writes one: rounded, and safe from a bad radius."""
    try:
        return f"{pi * r ** 2:.2f} cm², {2 * pi * r:.1f} cm round"
    except TypeError:
        return "not a number"


def shadowed(math):
    """A parameter named math hides the module."""
    return math + 1
