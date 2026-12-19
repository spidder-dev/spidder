"""Python's itertools and functools.reduce, in helpers, imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception with the same message. CPython gives iterators, so each
helper makes a list of one, as an app would. Plain Python: nothing here
imports spidder. Both ways to import are used.
"""

import functools
import itertools
from functools import reduce
from itertools import accumulate, combinations, groupby, islice, permutations, product


def add(a, b):
    return a + b


def double(x):
    return x * 2


def chained(a, b):
    return [list(itertools.chain(a, b)), list(itertools.chain()), list(itertools.chain.from_iterable([a, b]))]


def chain_error():
    return list(itertools.chain(1))


def running(xs):
    return [list(accumulate(xs)), list(accumulate(xs, max)), list(accumulate(xs, min)), list(accumulate(xs, add)),
            list(accumulate(xs, lambda a, b: a * b)), list(accumulate(xs, initial=100)), list(accumulate(xs, func=None))]


def runs(items):
    return [(key, list(group)) for key, group in groupby(items)]


def runs_by(words):
    return [(key, list(group)) for key, group in groupby(words, key=len)]


def runs_lambda(words):
    return [(key, len(list(group))) for key, group in groupby(sorted(words), lambda w: w[0])]


def chosen(items, r):
    return list(combinations(items, r))


def chosen_again(items, r):
    return list(itertools.combinations_with_replacement(items, r))


def arranged(items, r):
    return list(permutations(items, r))


def arranged_all(items):
    return list(permutations(items))


def crossed(a, b):
    return list(product(a, b))


def crossed_repeat(a, n):
    return list(product(a, repeat=n))


def crossed_none():
    return list(product())


def sliced(items, stop):
    return list(islice(items, stop))


def sliced_from(items, start, stop, step):
    return list(islice(items, start, stop, step))


def longest(a, b):
    return [list(itertools.zip_longest(a, b)), list(itertools.zip_longest(a, b, fillvalue="-"))]


def pairs(items):
    return list(itertools.pairwise(items))


def batches(items, n):
    return list(itertools.batched(items, n))


def batches_strict(items, n):
    return list(itertools.batched(items, n, strict=True))


def picked(items, selectors):
    return list(itertools.compress(items, selectors))


def whiles(xs):
    return [list(itertools.takewhile(lambda x: x < 4, xs)), list(itertools.dropwhile(lambda x: x < 4, xs)),
            list(itertools.filterfalse(lambda x: x % 2, xs)), list(itertools.filterfalse(None, [0, 1, "", "a", None]))]


def repeated(x, n):
    return list(itertools.repeat(x, n))


def reduced(xs):
    return [reduce(add, xs), reduce(lambda a, b: a * b, xs), reduce(add, xs, 100), functools.reduce(max, xs), reduce(add, [], 7)]


def reduce_empty():
    return reduce(add, [])


def reduce_words(words):
    return reduce(lambda total, w: total + len(w), words, 0)


def mapped_helper(xs):
    return list(itertools.takewhile(lambda x: double(x) < 10, xs))


def schedule(people):
    """A helper as an app writes one: every pair meets once, two rounds a day."""
    pairings = [f"{a} & {b}" for a, b in combinations(people, 2)]
    days = list(itertools.batched(pairings, 2))
    return [f"day {n}: {', '.join(day)}" for n, day in enumerate(days, 1)]
