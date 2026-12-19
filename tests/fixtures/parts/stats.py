"""Python's statistics and string modules, and math.fsum, in helpers,
imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception with the same message. Plain Python: nothing here imports
spidder. Both ways to import are used.
"""

import math
import statistics
import string
from statistics import StatisticsError, mean, median, stdev
from string import capwords, digits


def averages(data):
    return [mean(data), statistics.fmean(data), median(data), statistics.median_low(data), statistics.median_high(data)]


def mean_of(data):
    return mean(data)


def fmean_of(data, weights):
    return statistics.fmean(data, weights)


def spread(data):
    return [statistics.variance(data), statistics.pvariance(data), stdev(data), statistics.pstdev(data)]


def spread_about(data, centre):
    return [statistics.variance(data, centre), statistics.pvariance(data, centre), stdev(data, centre), statistics.pstdev(data, centre)]


def sample_spread(data):
    return statistics.stdev(data)


def population_spread(data):
    return statistics.pvariance(data)


def other_means(data):
    return [statistics.geometric_mean(data), statistics.harmonic_mean(data)]


def harmonic_weighted(data, weights):
    return statistics.harmonic_mean(data, weights)


def geometric(data):
    return statistics.geometric_mean(data)


def harmonic(data):
    return statistics.harmonic_mean(data)


def grouped(data, interval):
    return statistics.median_grouped(data, interval)


def modes(data):
    return [statistics.mode(data), statistics.multimode(data)]


def mode_of(data):
    return statistics.mode(data)


def cuts(data, n, method):
    return statistics.quantiles(data, n=n, method=method)


def relations(x, y):
    return [statistics.covariance(x, y), statistics.correlation(x, y), statistics.correlation(x, y, method="ranked"),
            list(statistics.linear_regression(x, y)), list(statistics.linear_regression(x, y, proportional=True))]


def correlate(x, y, method):
    return statistics.correlation(x, y, method=method)


def regress(x, y):
    return list(statistics.linear_regression(x, y))


def caught(data):
    try:
        return mean(data)
    except StatisticsError as e:
        return f"caught: {e}"


def caught_by_module(data):
    try:
        return stdev(data)
    except statistics.StatisticsError:
        return "caught by statistics.StatisticsError"


def caught_as_value_error(data):
    try:
        return median(data)
    except ValueError as e:
        return f"a ValueError: {e}"


def exact_sum(values):
    return math.fsum(values)


def letters():
    return [string.ascii_lowercase, string.ascii_uppercase, string.ascii_letters, digits, string.hexdigits, string.octdigits,
            string.punctuation, string.whitespace, string.printable]


def capitalised(text, sep):
    return [capwords(text), string.capwords(text, sep)]


def strong_password(text):
    """A helper as an app writes one."""
    kinds = [any([c in string.ascii_lowercase for c in text]), any([c in string.ascii_uppercase for c in text]),
             any([c in digits for c in text]), any([c in string.punctuation for c in text])]
    return f"{sum(kinds)} of 4 kinds, {len(text)} characters"


def report(scores):
    """A helper as an app writes one."""
    return f"mean {mean(scores):.1f}, median {median(scores)}, spread {stdev(scores):.2f}, best {max(scores)}"
