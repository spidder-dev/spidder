"""Python's collections module, in helpers, imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception with the same message. Plain Python: nothing here imports
spidder. Both ways to import are used.
"""

import collections
from collections import Counter, defaultdict


def counted(items):
    return str(Counter(items))


def common(items, n):
    return Counter(items).most_common(n)


def all_common(items):
    return Counter(items).most_common()


def reading(items, key):
    counts = Counter(items)
    return [counts[key], key in counts, len(counts), counts.total(), counts.get(key, "none"), sorted(counts.elements())]


def literal_key():
    counts = Counter("hello")
    return [counts["l"], counts["z"], "z" in counts, str(counts)]


def updated(items, more, fewer):
    counts = Counter(items)
    counts.update(more)
    counts.subtract(fewer)
    return str(counts)


def counting_by_hand(words):
    counts = Counter()
    for word in words:
        counts[word] += 1
    return [str(counts), counts.most_common(1)]


def arithmetic(a, b):
    x, y = Counter(a), Counter(b)
    return [str(x + y), str(x - y), str(x | y), str(x & y), str(+Counter({"p": 1, "q": -2})), str(-Counter({"p": 1, "q": -2}))]


def equal():
    return [Counter({"a": 1}) == Counter({"a": 1, "b": 0}), Counter("ab") == {"a": 1, "b": 1}, Counter("ab") == Counter("abb"),
            Counter() == {}]


def counter_errors(which):
    if which == 1:
        return Counter([[1]])
    if which == 2:
        return Counter(5)
    if which == 3:
        return Counter("a") + {"a": 1}
    return Counter("a") + 1


def as_json_ready(items):
    counts = Counter(items)
    return {**counts}


def grouped(words):
    groups = defaultdict(list)
    for word in words:
        groups[word[0]] = groups[word[0]] + [word]
    return [str(groups), groups["a"], sorted(groups.keys())]


def tallied(words):
    seen = collections.defaultdict(int)
    for word in words:
        seen[word] += 1
    return [str(seen), seen["missing"], str(seen)]


def factories():
    made = [defaultdict(int), defaultdict(float), defaultdict(str), defaultdict(bool), defaultdict(list), defaultdict(dict),
            defaultdict(set), defaultdict(tuple)]
    return [str(d["k"]) for d in made] + [str(defaultdict(int, {"a": 1})), str(defaultdict(list, [("x", [1])]))]


def no_factory(key):
    d = defaultdict(None, {"a": 1})
    return [str(d), d[key]]


def missing_reads(key):
    """`.get()` and `in` do not make a key; reading one does."""
    d = defaultdict(list)
    before = [d.get(key), key in d, len(d)]
    made = d[key]
    return before + [made, key in d, len(d), str(d)]


def word_report(text):
    """A helper as an app writes one."""
    counts = Counter([word.strip(".,!?").lower() for word in text.split()])
    lines = [f"{word}: {n}" for word, n in counts.most_common(3)]
    return lines + [f"{len(counts)} different words, {counts.total()} in all"]
