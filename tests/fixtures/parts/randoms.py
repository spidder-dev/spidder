"""Python's random module, in helpers, imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception with the same message. Each helper seeds the generator first,
so its numbers are CPython's numbers. Plain Python: nothing here imports
spidder. Both ways to import are used.
"""

import random
from random import choice, randint, sample, seed


def floats(s, n):
    random.seed(s)
    return [random.random() for _ in range(n)]


def words(s):
    """Past the generator's 624 words, so it makes its next batch."""
    seed(s)
    drawn = [random.getrandbits(32) for _ in range(700)]
    return drawn[620:630] + drawn[-3:]


def bits(s, k):
    random.seed(s)
    return random.getrandbits(k)


def ints(s, a, b):
    seed(s)
    return [randint(a, b) for _ in range(8)]


def below(s, stop):
    random.seed(s)
    return [random.randrange(stop) for _ in range(6)]


def stepped(s, start, stop, step):
    random.seed(s)
    return [random.randrange(start, stop, step) for _ in range(6)]


def step_without_stop(s, start, step):
    random.seed(s)
    return random.randrange(start, step=step)


def picks(s, items):
    random.seed(s)
    return [choice(items) for _ in range(5)]


def shuffled(s, items):
    random.seed(s)
    mine = list(items)
    random.shuffle(mine)
    return mine


def sampled(s, items, k):
    random.seed(s)
    return sample(items, k)


def sampled_counts(s, items, counts, k):
    random.seed(s)
    return random.sample(items, k, counts=counts)


def sampled_range(s, n, k):
    random.seed(s)
    return random.sample(range(n), k)


def chosen(s, items, k):
    random.seed(s)
    return random.choices(items, k=k)


def weighted(s, items, weights, k):
    random.seed(s)
    return random.choices(items, weights=weights, k=k)


def cumulative(s, items, cum, k):
    random.seed(s)
    return random.choices(items, cum_weights=cum, k=k)


def both_weights(s):
    random.seed(s)
    return random.choices([1, 2], [1, 1], cum_weights=[1, 2])


def weights_as_k(s):
    random.seed(s)
    return random.choices([1, 2], 3)


def uniforms(s, a, b):
    random.seed(s)
    return [random.uniform(a, b) for _ in range(4)]


def reseeded(s):
    """The same seed twice gives the same numbers."""
    random.seed(s)
    first = [random.random(), randint(1, 100)]
    random.seed(s)
    return first == [random.random(), randint(1, 100)]


def dice(s):
    """A helper as an app writes one."""
    random.seed(s)
    faces = ["⚀", "⚁", "⚂", "⚃", "⚄", "⚅"]
    rolls = [randint(1, 6) for _ in range(3)]
    return " ".join([faces[r - 1] for r in rolls]) + f", total {sum(rolls)}"
