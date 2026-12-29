"""Helpers with statements, imported by tests/fixtures/logic.py.

tools/helpers-oracle.py runs each one in CPython; tests/helpers.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception. Plain Python: nothing here imports spidder.
"""

from abc import ABC, abstractmethod
from collections import Counter, defaultdict
from contextlib import suppress
from dataclasses import asdict, dataclass, field, replace
from enum import Enum, auto
from typing import ClassVar, TypedDict

LIMIT = 3


# --- Choosing ---------------------------------------------------------------


def grade(score):
    """A letter for a score."""
    if score >= 90:
        return "A"
    elif score >= 75:
        return "B"
    elif score >= 50:
        return "C"
    else:
        return "F"


def describe(value):
    if not value:
        return "empty"
    if value == [1]:
        return "one"
    return "other"


def sign(n):
    if n > 0:
        result = "positive"
    elif n < 0:
        result = "negative"
    else:
        result = "zero"
    return result


def nothing(x):
    if x:
        return


def falls_off(x):
    total = x * 2  # noqa: F841 - on purpose: no `return`, so the call gives None


# --- Loops ------------------------------------------------------------------


def summary(orders):
    counts = {}
    total = 0
    for order in orders:
        if order["status"] == "cancelled":
            continue
        counts[order["status"]] = counts.get(order["status"], 0) + 1
        try:
            total += float(order["amount"])
        except ValueError:
            pass
    return {"counts": counts, "total": total}



def stats(numbers):
    total = 0
    count = 0
    biggest = None
    for n in numbers:
        if n < 0:
            continue
        total += n
        count += 1
        if biggest is None or n > biggest:
            biggest = n
    if count == 0:
        return {"count": 0, "mean": None, "biggest": None}
    return {"count": count, "mean": total / count, "biggest": biggest}


def letters(text):
    out = []
    for ch in text:
        if ch == " ":
            continue
        out.append(ch.upper())
    return out


def keys_of(d):
    out = []
    for key in d:
        out.append(key)
    return out


def pairs(items):
    out = []
    for i, item in enumerate(items):
        out.append(f"{i}:{item}")
    for key, value in {"a": 1, "b": 2}.items():
        out.append(f"{key}={value}")
    for x, y in zip(items, [10, 20]):
        out.append(x + str(y))
    return out


def first_over(numbers, limit):
    found = None
    for n in numbers:
        if n > limit:
            found = n
            break
    return found


def collatz(n):
    steps = 0
    while n != 1:
        if n % 2 == 0:
            n //= 2
        else:
            n = 3 * n + 1
        steps += 1
    return steps


def grid(rows, cols):
    out = []
    for r in range(rows):
        row = []
        for c in range(cols):
            if c > r:
                break
            row.append(r * cols + c)
        out.append(row)
    return out


def countdown(n):
    out = []
    while True:
        if n <= 0:
            break
        out.append(n)
        n -= 1
    return out


def last_seen(items):
    for item in items:
        pass
    return item


# --- Assignment -------------------------------------------------------------


def operators(x):
    x += 3
    x -= 1
    x *= 4
    x /= 2
    x //= 3
    x **= 2
    x %= 7
    return x


def build_text(words):
    text = ""
    for word in words:
        if text:
            text += ", "
        text += word
    return text


def fib(n):
    a, b = 0, 1
    out = []
    while len(out) < n:
        out.append(a)
        a, b = b, a + b
    return out


def unpack(values):
    first, second = values
    return [second, first]


def join_lists(a, b):
    return a + b


def add_any(a, b):
    total = a
    total += b
    return total


# --- Changing a list or dict the function made ------------------------------


def list_changes(n):
    items = []
    for i in range(n):
        items.append(i)
    items.extend([10, 11])
    items.extend("ab")
    items.insert(0, "start")
    items.insert(-1, "near end")
    items.insert(100, "end")
    items.remove(10)
    items.pop()
    items.pop(0)
    items[0] = "zero"
    items[-1] = "last"
    del items[1]
    return items


def removes_dict(rows):
    mine = list(rows)
    mine.remove({"id": 2})
    return mine


def remove_missing(n):
    items = [1, 2]
    items.remove(n)
    return items


def pop_empty():
    items = []
    items.pop()
    return items


def set_out_of_range(i):
    items = [1, 2, 3]
    items[i] = 0
    return items


def emptied():
    items = [1, 2]
    items.clear()
    counts = {"a": 1}
    counts.clear()
    return [items, counts]


def word_counts(text):
    counts = {}
    for word in text.lower().split():
        if word in counts:
            counts[word] += 1
        else:
            counts[word] = 1
    return counts


def dict_changes():
    d = {"a": 1, "b": 2}
    d["c"] = 3
    d.update({"a": 10, "z": 26})
    d.update([["p", 1], ["q", 2]])
    d.pop("b")
    del d["c"]
    return d


def bump_missing():
    d = {}
    d["k"] += 1
    return d


def pop_missing(key):
    d = {"a": 1}
    d.pop(key)
    return d


def sorted_copy(items):
    mine = sorted(items)
    mine.append(0)
    return [mine, items]


# --- Errors -----------------------------------------------------------------


def parse_age(text):
    try:
        age = int(text)
    except ValueError as e:
        return "not a number: " + str(e)
    if age < 0:
        raise ValueError("negative")
    return age


def safe_get(items, i):
    try:
        return items[i]
    except (IndexError, TypeError):
        return "missing"


def lookup(d, key):
    try:
        return d[key]
    except LookupError:
        return "no such key"


def divide(a, b):
    try:
        return a / b
    except ArithmeticError as e:
        return f"error: {e}"


def catch_all(x):
    try:
        return 10 // x
    except:
        return "caught"


def reraise(x):
    try:
        return 10 // x
    except ZeroDivisionError:
        raise


def uncaught(x):
    try:
        return int(x)
    except KeyError:
        return "never"


def finally_runs(x):
    log = []
    try:
        log.append("try")
        if x:
            raise RuntimeError("boom")
        log.append("no error")
    except RuntimeError as e:
        log.append(f"caught {e}")
    finally:
        log.append("finally")
    return log


def finally_in_loop(n):
    log = []
    for i in range(n):
        try:
            if i == 1:
                continue
            if i == 3:
                break
            log.append(i)
        finally:
            log.append("f" + str(i))
    return log


def raise_plain():
    raise NotImplementedError


def raise_number():
    raise ValueError(42)


def raise_caught_as_parent():
    try:
        raise NotImplementedError("later")
    except RuntimeError as e:
        return "runtime: " + str(e)


# --- map, filter and isinstance ----------------------------------------------


def labels(items):
    return ", ".join(map(str, items))


def shouted(words):
    return list(map(str.upper, words))


def lengths(words):
    return list(map(len, words))


def squares(numbers):
    return list(map(lambda n: n * n, numbers))


def graded(scores):
    return list(map(grade, scores))


def evens(numbers):
    return list(filter(lambda n: n % 2 == 0, numbers))


def present(values):
    return list(filter(None, values))


def total_of_ints(values):
    total = 0
    for value in values:
        if isinstance(value, bool):
            continue
        if isinstance(value, int):
            total += value
    return total


def kinds(values):
    out = []
    for value in values:
        if isinstance(value, str):
            out.append("str")
        elif isinstance(value, (list, dict)):
            out.append("container")
        elif isinstance(value, float):
            out.append("float")
        elif isinstance(value, int):
            out.append("int")
        else:
            out.append("other")
    return out


# --- Tuples -----------------------------------------------------------------


def tuple_basics():
    t = (1, "a")
    u = t + (2.5,)
    return [str(t), str(u), str((1,)), str(()), len(u), u[1], str(u[1:]), str(u[::-1]), str(t * 2),
            "a" in t, t == (1, "a"), str(tuple([1, 2])), str(tuple("ab")), str(tuple())]


def tuple_is_not_list(values):
    return [tuple(values) == list(values), tuple(values) == tuple(values), list(values) == list(values)]


def tuple_order(a, b):
    return [tuple(a) < tuple(b), tuple(a) <= tuple(b), tuple(a) == tuple(b)]


def tuple_against_list(values):
    return tuple(values) < list(values)


def join_tuple(a, b):
    return str(tuple(a) + b)


def from_builtins(text):
    return [str(list(enumerate(text))), str(list(zip(text, [1, 2]))), str(list({"a": 1, "b": 2}.items()))]


def swapped(pairs):
    out = []
    for a, b in pairs:
        out.append((b, a))
    return str(out)


def bounds(numbers):
    return min(numbers), max(numbers)


def spread(numbers):
    low, high = bounds(numbers)
    return high - low


def nested():
    point = (1, 2)
    return str({"point": point, "points": [point, (3, 4)]})


def order(a, b):
    return [a < b, a <= b, a > b, a >= b]


def tuple_kinds(values):
    return [isinstance(tuple(values), tuple), isinstance(tuple(values), list), isinstance(list(values), tuple),
            str(sorted(tuple(values)))]


# --- Sets -------------------------------------------------------------------


def set_basics(items):
    s = set(items)
    return [len(s), sorted(s), 2 in s, 9 in s, s == set(reversed(items)), bool(s), bool(set()),
            str(set()), str({1}), str({"a"}), isinstance(s, set), isinstance(s, list)]


def set_ops(a, b):
    x = set(a)
    y = set(b)
    return [sorted(x | y), sorted(x & y), sorted(x - y), sorted(x ^ y), x <= y, x < y, x >= y, x > y, x == y,
            sorted(x.union(b)), sorted(x.intersection(b)), sorted(x.difference(b)),
            sorted(x.symmetric_difference(b)), x.issubset(b), x.issuperset(b), x.isdisjoint(b)]


def tag_set(posts):
    return sorted({post["tag"] for post in posts if post["tag"]})


def seen_twice(words):
    seen = set()
    twice = set()
    for word in words:
        if word in seen:
            twice.add(word)
        seen.add(word)
    return sorted(twice)


def set_changes():
    s = {1, 2, 3}
    s.add(4)
    s.discard(1)
    s.discard(99)
    s.remove(2)
    s.update([5, 6])
    out = sorted(s)
    s.clear()
    return [out, len(s)]


def remove_from_set(item):
    s = {1, 2}
    s.remove(item)
    return sorted(s)


def hash_rules():
    return [len({1, True, 1.0}), len({(1, 2), (1, 2)}), (1, 2) in {(1, 2)}, len({None, None, "", 0})]


def unhashable():
    return len({(1, 2), [3]})


def unhashable_lookup(item):
    return item in {1, 2}


def set_of_pairs(pairs):
    s = set()
    for a, b in pairs:
        s.add((a, b))
    return sorted(s)


def set_against_list(items):
    return set(items) < list(items)


def bits(a, b):
    return [a | b, a & b, a ^ b]


def any_left(a, b, as_sets):
    """What `|`, `&` and `^` give is empty or not, of sets as of numbers."""
    if as_sets:
        a, b = set(a), set(b)
    return ["some" if a | b else "none", "some" if a & b else "none", "some" if a ^ b else "none", not (a & b)]


def joined(a, b):
    """A new dict: `b`'s values win, in `a`'s place, and neither changes."""
    both = a | b
    return [both, list(both), a, b, "some" if a | b else "none", len(a | b), [key for key in a | b]]


def joined_keys():
    both = {1: "a", (0, 0): "b"} | {True: "c", "k": "d", None: "e"}
    return [str(both), len(both), both[1], both[None]]


def joined_changed(more):
    mine = {"a": 1} | more
    mine["z"] = 0
    seen = {1} | set(more)
    seen.discard(1)
    return [mine, more, sorted(seen)]


def not_joined(a, b):
    return a & b


# --- Dataclasses ------------------------------------------------------------


@dataclass
class Item:
    name: str
    price: float
    qty: int = 1
    tags: list = field(default_factory=list)


@dataclass(frozen=True)
class Order:
    id: int
    items: list


def record_basics():
    a = Item("tea", 2.5)
    b = Item("tea", 2.5, qty=1)
    c = replace(a, qty=3)
    return [str(a), a == b, a == c, c.qty, a.qty, a.name, bool(Item("x", 0)), isinstance(a, Item),
            isinstance(a, dict), isinstance(asdict(a), dict), str(asdict(c)), str([a, c])]


def own_defaults():
    a = Item("a", 1)
    b = Item("b", 2)
    c = replace(a, tags=a.tags + ["x"])
    return [a.tags, b.tags, c.tags]


def from_rows(rows):
    return [str(Item(**row)) for row in rows]


def cart_total(rows):
    items = [Item(**row) for row in rows]
    total = 0
    for item in items:
        total += item.price * item.qty
    return total


def cheapest_first(rows):
    return [item.name for item in sorted([Item(**row) for row in rows], key=lambda item: item.price)]


def nested_asdict():
    return str(asdict(Order(1, [Item("a", 1), Item("b", 2, tags=["t"])])))


def missing_field():
    return Item("a", 1).colour


def field_of_a_dict(d):
    return d.name


def replace_unknown():
    return replace(Item("a", 1), colour="red")


def record_in_set():
    return len({Item("a", 1)})


def records_differ_by_class():
    return Order(1, []) == Item("a", 1)


# --- Scope ------------------------------------------------------------------


def maybe(flag):
    if flag:
        x = 1
    return x


def previous(items):
    # `prev` is read on a later pass than the one that sets it, which a
    # linter cannot follow but Python allows.
    out = []
    for item in items:
        if out:
            out.append(prev + item)  # noqa: F821
        prev = item  # noqa: F841
        out.append(item)
    return out


def shadow():
    total = LIMIT * 2
    return total


def unbound_constant():
    # On purpose: assigning LIMIT below makes it local to the whole function,
    # so this read raises UnboundLocalError instead of reading the constant.
    value = LIMIT  # noqa: F823
    LIMIT = 4  # noqa: F841
    return value


def in_comprehension(items):
    scale = 10
    return [x * scale for x in items if x != scale]


def recurse(n):
    if n <= 1:
        return 1
    return n * recurse(n - 1)


def uses_helper(scores):
    out = []
    for score in scores:
        out.append(grade(score))
    return out


# Comprehensions, unpacking and `:=`.


def generated(xs):
    words = [str(x) for x in xs]
    return [sum(x * 2 for x in xs if x > 1), any(x > 2 for x in xs), all(x > 0 for x in xs),
            "-".join(w + w for w in words), sorted(x % 5 for x in xs)]


def counted(words):
    counts = {word: 0 for word in words}
    for word in words:
        counts[word] += 1
    return [counts, {word: n for word, n in counts.items() if n > 1}]


def products(rows):
    return {f"{r}{c}": r * c for r in rows for c in rows if c >= r}


def flattened(rows):
    return [[x for row in rows for x in row],
            [x * 10 for row in rows if len(row) > 1 for x in row if x % 2 == 0],
            [[a, b, c] for a in range(4) for b in range(a) for c in range(b)],
            [[x, x] for row in rows for x in row]]


def numbered(pairs):
    out = []
    for i, (a, b) in enumerate(pairs):
        out.append(f"{i}:{a + b}")
    return [out, [a * b for _, (a, b) in enumerate(pairs)]]


def starred(xs):
    first, *rest = xs
    head, *middle, tail = xs
    return [first, rest, head, middle, tail]


def starred_nested(rows):
    (a, *b), c = rows
    return [a, b, c, [len(rest) for _, *rest in rows[0:1]]]


def starred_text(text):
    first, *rest = text
    return [first, rest, [*text, "!"]]


def spreads(a, b):
    return [[*a, 0, *b], sorted({*a, *b}), list((*a, "end"))]


def walrus(xs):
    if (n := len(xs)) > 2:
        label = f"long {n}"
    else:
        label = f"short {n}"
    out = []
    i = 0
    while (i := i + 1) <= len(xs):
        out.append(xs[i - 1])
    total = 0
    sums = [total := total + x for x in xs]
    return [label, out, sums, total, [(y := n * 2), y + 1]]


# --- More builtins and methods ----------------------------------------------


def list_methods(words):
    out = list(words)
    first = out.pop(0)
    out.sort(key=len, reverse=True)
    backwards = out.copy()
    backwards.reverse()
    return [first, out, backwards, out.index("bb"), out.count("a")]


def dict_methods():
    d = {"a": 1, "b": 2}
    gone = d.pop("a")
    missing = d.pop("z", 0)
    d.pop("q", None)
    made = d.setdefault("c", [3])
    d.setdefault("b", 99)
    last = d.popitem()
    return [gone, missing, made, last, d]


def popitem_empty():
    d = {}
    return d.popitem()


def pop_returned():
    stack = [1, 2, 3]
    return [stack.pop(), stack.pop(0), stack]


def text_methods(text):
    head, sep, tail = text.partition(":")
    return [
        head, sep, tail, text.rsplit(" ", 1), text.splitlines(), text.removeprefix("Re: "),
        text.title().istitle(), text.center(20, "*"), text.count("e"), text.rfind("e"),
        text.swapcase(), text.find("e", 5), text.ljust(3), text.isalpha(),
    ]


def text_index(text, part):
    return text.index(part)


def formatting(name, amount):
    return [
        "{} owes {:.2f}".format(name, amount), "{who}: {n:>5}".format(who=name, n=amount),
        format(amount, ",.1f"), repr(name), hex(255), oct(8), bin(5), divmod(17, 5),
        chr(ord("a") + 1), pow(3, 4, 5), "{0}{1}{0}".format("ab", "-"),
    ]


def keyword_calls(words):
    return [
        round(number=2.567, ndigits=1), sorted(words, key=len), max(words, key=len),
        min(words, key=len, default=""), max([], default=None), sum([1, 2], start=10),
        [list(pair) for pair in enumerate(words, start=1)], "a b c".split(maxsplit=1),
        min(3, 1, 2), max(words, key=lambda word: word[-1]),
    ]


def empty_max():
    return max([], key=len)


def dict_builtin(pairs):
    built = dict(pairs)
    built["extra"] = 1
    return [built, dict(a=1, b=2), dict({"x": 1}, y=2), dict()]


# --- Loop else and assert ---------------------------------------------------


def find_index(items, wanted):
    found = -1
    for index, item in enumerate(items):
        if item == wanted:
            found = index
            break
    else:
        found = -2
    return found


def smallest_factor(n):
    k = 2
    while k * k <= n:
        if n % k == 0:
            break
        k += 1
    else:
        return n
    return k


def rows_until_negative(rows):
    out = []
    for row in rows:
        for cell in row:
            if cell < 0:
                break
            out.append(cell)
        else:
            out.append("|")
    return out


def checked(n, message):
    assert n > 0, message
    assert n != 5
    return n * 2


# --- match ------------------------------------------------------------------


def shape(value):
    match value:
        case None:
            return "nothing"
        case True | False:
            return "flag"
        case 0 | 1 as small:
            return f"small {small}"
        case int(n) if n < 0:
            return f"negative {n}"
        case int() | float():
            return "number"
        case str(text) if not text:
            return "empty text"
        case str():
            return "text " + value
        case []:
            return "empty list"
        case [x]:
            return f"one {x}"
        case [first, *rest] if first == "cmd":
            return f"command {rest}"
        case [a, b, *_, last]:
            return f"{a} {b} .. {last}"
        case {"type": "point", "x": x, "y": y}:
            return f"point {x},{y}"
        case {"type": kind, **others}:
            return f"{kind} with {sorted(others)}"
        case {}:
            return "dict"
        case _:
            return "other"


def pair_or_not(value):
    match value:
        case [a, b]:
            return f"pair {a} {b}"
        case (_, _, _):
            return "three"
    return "not"


def pairs_and_strings():
    return [pair_or_not((1, 2)), pair_or_not("ab"), pair_or_not("abc"), pair_or_not({"a": 1, "b": 2})]


def item_kind(value):
    match value:
        case Item(name="tea"):
            return "tea"
        case Item(name, price) if price > 10:
            return f"pricey {name}"
        case Item(_, _, _, [first, *_]):
            return f"tagged {first}"
        case Item(qty=0 | 1):
            return "single"
        case Item():
            return "item"
    return "other"


def item_kinds():
    return [
        item_kind(Item("tea", 1)), item_kind(Item("cake", 12)), item_kind(Item("bun", 2, tags=["warm"])),
        item_kind(Item("bun", 2)), item_kind(Item("bun", 2, qty=3)), item_kind(3),
    ]


# --- *args and **kwargs -----------------------------------------------------


def gather(first, *rest, scale=1, **extra):
    return [first, list(rest), scale, extra]


def clamp(value, /, low=0, high=10):
    return max(low, min(value, high))


def by_position(a, /, **named):
    return [a, named]


def positional_only():
    return [clamp(15), clamp(-2, low=-1), clamp(5, 0, 4), by_position(1, a=2)]


def gathered(xs, more):
    return [gather(1), gather(1, 2, 3), gather(1, *xs, scale=2), gather(1, b=2, **more), gather(first=0, a="x")]


# --- Generators -------------------------------------------------------------


def naturals():
    n = 0
    while True:
        yield n
        n += 1


def evens_below(limit):
    for n in naturals():
        if n >= limit:
            return
        if n % 2 == 0:
            yield n


def chained(xs):
    yield from xs
    yield from evens_below(5)


def generator_use(xs):
    it = iter(xs)
    first = next(it, "none")
    second = next(it, "none")
    return [first, second, list(chained(xs)), sum(evens_below(10)), list(evens_below(0))]


def iter_kinds(word, table):
    letters = iter(word)
    keys = iter(table)
    return [next(letters), next(letters), next(keys), list(iter((1, 2))), next(letters, "end")]


def generator_values():
    g = evens_below(7)
    return [bool(g), 2 in g, list(g), isinstance(g, dict), isinstance(iter([1]), list), 9 in evens_below(9)]


def resume_after_break(xs):
    it = iter(xs)
    first = []
    for x in it:
        if x == 2:
            break
        first.append(x)
    return [first, next(it, None), list(it)]


def short_circuits():
    g = evens_below(20)
    h = evens_below(20)
    return [any(g), next(g), all(h), next(h), any(evens_below(0)), all(evens_below(0)), list(enumerate(evens_below(5)))]


def pairs_of(n):
    for i in range(n):
        yield [str(i), i * i]


def generator_builtins():
    return [
        sorted(evens_below(7), reverse=True), ",".join(map(str, evens_below(7))), list(zip(evens_below(7), "abc")),
        max(evens_below(7)), min(evens_below(7)), sum(evens_below(7)), set(evens_below(3)) == {0, 2},
        list(tuple(evens_below(5))), dict(pairs_of(3)), list(filter(None, evens_below(5))),
        [n * 2 for n in evens_below(5)], list(reversed(list(evens_below(5)))), sorted(evens_below(5), key=lambda n: -n),
        Counter(str(n % 4) for n in evens_below(9)), updated(pairs_of(2)),
    ]


def updated(pairs):
    table = {"x": 1}
    table.update(pairs)
    return table


def generator_len():
    return len(evens_below(3))


def next_of_empty():
    return next(iter([]))


def next_of_list(xs):
    return next(xs)


# --- Functions inside functions, nonlocal and global ------------------------

CALLS = 0


def tick():
    global CALLS
    CALLS += 1
    return CALLS


def ticks():
    global CALLS
    CALLS = 0
    tick()
    tick()
    return [tick(), CALLS]


def counter_demo(steps):
    count = 0

    def bump(by=1):
        nonlocal count
        count += by
        return count

    for _ in range(steps):
        bump()
    bump(by=10)

    def fact(n):
        return 1 if n <= 1 else n * fact(n - 1)

    def negate(x):
        return -x

    return [count, fact(5), list(map(negate, [1, 2])), sorted([3, 1, 2], key=negate)]


# --- with suppress, and try with else ---------------------------------------


def quiet_ints(texts):
    out = []
    for text in texts:
        with suppress(ValueError):
            out.append(int(text))
    return out


def quiet_lookup(xs, index):
    found = "missing"
    with suppress(IndexError, KeyError):
        found = xs[index]
    return found


def try_else(text):
    steps = []
    try:
        n = int(text)
    except ValueError:
        steps.append("bad")
    else:
        steps.append(f"good {n}")
    finally:
        steps.append("done")
    return steps


def else_raises(text):
    try:
        n = int(text)
    except ValueError:
        return "caught"
    else:
        return [1][n]


# --- Grouping into a dict ---------------------------------------------------


def group_words(words):
    by_letter = {}
    by_length = defaultdict(list)
    for word in words:
        by_letter.setdefault(word[0], []).append(word)
        by_length[str(len(word))].append(word)
    return [by_letter, dict(by_length)]


# --- Classes ------------------------------------------------------------------


class Stack:
    """A stack."""

    LIMIT = 3

    def __init__(self, items=None):
        self.items = list(items) if items else []

    def push(self, item):
        if len(self.items) >= self.LIMIT:
            raise OverflowError("full")
        self.items.append(item)
        return self

    def pop(self):
        return self.items.pop()

    def peek(self):
        return self.items[-1] if self.items else None

    def __len__(self):
        return len(self.items)

    def __repr__(self):
        return f"Stack({self.items})"

    def __iter__(self):
        yield from reversed(self.items)

    def __contains__(self, item):
        return item in self.items

    @property
    def size(self):
        return len(self.items)

    @staticmethod
    def make(n):
        s = Stack()
        for i in range(n):
            s.push(i)
        return s

    @classmethod
    def of(cls, *items):
        return cls(items)


class SortedStack(Stack):
    """Changes `items`, which its base keeps new, in place."""

    def push(self, item):
        super().push(item)
        self.items.sort()
        return self


def sorted_stack(values):
    s = SortedStack()
    for value in values:
        s.push(value)
    return [repr(s), s.peek(), len(s), isinstance(s, Stack)]


class Shape(ABC):
    def __init__(self, name):
        self.name = name

    @abstractmethod
    def area(self): ...

    def describe(self):
        return f"{self.name}: {self.area():.1f}"


class Square(Shape):
    def __init__(self, side):
        super().__init__("square")
        self.side = side

    def area(self):
        return self.side**2


class Circle(Shape):
    def __init__(self, r):
        super().__init__("circle")
        self.r = r

    def area(self):
        return 3.14159 * self.r * self.r

    def __eq__(self, other):
        return isinstance(other, Circle) and other.r == self.r

    def __hash__(self):
        return hash(self.r)


@dataclass(order=True)
class Version:
    major: int
    minor: int = 0

    def bump(self):
        return replace(self, minor=self.minor + 1)

    def __str__(self):
        return f"v{self.major}.{self.minor}"


@dataclass(frozen=True)
class Point:
    x: int
    y: int

    def __add__(self, other):
        return Point(self.x + other.x, self.y + other.y)

    def __neg__(self):
        return Point(-self.x, -self.y)


@dataclass
class Bag:
    name: str
    items: list = field(default_factory=list)
    count: ClassVar[int] = 0

    def __post_init__(self):
        self.items = list(self.items)

    def add(self, item):
        self.items.append(item)


class Color(Enum):
    RED = "red"
    GREEN = "green"
    BLUE = "blue"

    def label(self):
        return self.value.upper()


class Level(Enum):
    LOW = auto()
    MID = auto()
    HIGH = auto()


class Movie(TypedDict):
    title: str
    year: int


class NotFound(LookupError):
    pass


class Timer:
    def __init__(self):
        self.log = []

    def __enter__(self):
        self.log.append("enter")
        return self

    def __exit__(self, exc_type, exc, tb):
        self.log.append(f"exit {exc_type is not None}")
        return False


class Quiet:
    def __enter__(self):
        return None

    def __exit__(self, exc_type, exc, tb):
        return True


def quiet(n):
    with Quiet():
        if n == 0:
            raise ValueError("zero")
        return 10 // n
    return -1


class Counter2:
    def __init__(self):
        self.n = 0

    def __iter__(self):
        return self

    def __next__(self):
        if self.n >= 3:
            raise StopIteration
        self.n += 1
        return self.n


def stack_ops():
    s = Stack()
    s.push(1)
    s.push(2)
    s.push(3)
    out = [len(s), s.peek(), s.size, repr(s), str(s), list(s), 2 in s, 9 in s]
    out.append(s.pop())
    try:
        s.push(4)
        s.push(5)
    except OverflowError as e:
        out.append(str(e))
    out.append(bool(Stack()))
    return out


def stack_static():
    return [repr(Stack.make(2)), repr(Stack.of(7, 8)), Stack.LIMIT]


def shapes():
    out = []
    for shape in [Square(2), Circle(1)]:
        out.append(shape.describe())
        out.append(isinstance(shape, Shape))
        out.append(type(shape).__name__)
    out.append(Circle(1) == Circle(1))
    out.append(Circle(1) == Circle(2))
    out.append(len({Circle(1), Circle(1), Circle(2)}))
    out.append(Square(1) == Square(1))
    return out


def versions():
    a = Version(1, 2)
    b = a.bump()
    vs = sorted([Version(2), b, a, Version(1)])
    return [str(a), str(b), a < b, [str(v) for v in vs], repr(a), a == Version(1, 2)]


def points():
    p = Point(1, 2) + Point(3, 4)
    return [repr(p), repr(-p), len({Point(1, 2), Point(1, 2)}), p == Point(4, 6)]


def bags(given):
    b = Bag("b", given)
    b.add(3)
    return [b.items, given, repr(b), Bag.count]


def colors(name):
    c = Color(name)
    out = [str(c), repr(c), c.name, c.value, c.label(), c is Color.RED, c == Color.RED]
    out.append([m.name for m in Color])
    out.append(len(Color))
    out.append(Color["BLUE"].value)
    out.append(Level.MID.value)
    out.append(Color.RED in Color)
    return out


def bad_color():
    return Color("pink")


def movie():
    m = Movie(title="Up", year=2009)
    return [m, m["title"]]


def finder(key):
    try:
        if key == "x":
            raise NotFound(f"no {key}")
        return "found"
    except LookupError as e:
        return f"caught {e}"


def uncaught_custom():
    raise NotFound("gone")


class OutOfStock(KeyError):
    pass


def error_repr(which):
    # repr() of a caught error names its class, as Python writes it (#194).
    try:
        if which == "key":
            return {"a": 1}["price"]
        elif which == "int":
            return int("abc")
        elif which == "raised":
            raise ValueError("bad value")
        elif which == "raised_key":
            raise KeyError("id")
        elif which == "bare":
            raise ValueError
        elif which == "own":
            raise OutOfStock("milk")
        elif which == "quote":
            raise RuntimeError("shop's closed")
        return "none"
    except Exception as e:
        return [repr(e), str(e), f"{e!r}"]


def error_repr_changed():
    try:
        return int("x")
    except ValueError as e:  # noqa: F841 - on purpose: `e` set again is no longer the error
        e = "plain"
        return repr(e)


def error_repr_nested():
    try:
        return {}["outer"]
    except KeyError as e:
        try:
            return int("y")
        except ValueError as inner:
            return [repr(e), repr(inner), [repr(e) for _ in range(1)]]


def timed(fail):
    timer = Timer()
    with timer as t:
        name = type(t).__name__
        if fail == "key":
            raise KeyError("k")
    return [name, timer.log]


def timed_value():
    timer = Timer()
    try:
        with timer:
            raise ValueError("v")
    except ValueError:
        return timer.log + ["raised"]
    return []


def iterate_counter():
    c = Counter2()
    first = next(c)
    return [first, list(c), next(Counter2(), "x")]


def attrs():
    s = Stack([1])
    out = [getattr(s, "items"), getattr(s, "nope", "default"), hasattr(s, "items"), hasattr(s, "nope")]
    setattr(s, "extra", 5)
    out.append(s.extra)
    s.label = "mine"
    out.append(s.label)
    out.append(issubclass(Square, Shape))
    out.append(issubclass(Shape, Square))
    out.append(type(5).__name__)
    out.append(type("a") == type("b"))
    out.append(type(s) == Stack)
    return out


def no_attr():
    s = Stack()
    return s.missing


# --- Dict keys that are not strs ----------------------------------------------


def keys_int_keys():
    d = {1: "a", 2: "b"}
    d[3] = "c"
    del d[2]
    return [repr(d), list(d), d[1], 1 in d, "1" in d, 2 in d, len(d), sorted(d)[0] + 1]


def keys_same_key():
    # 1, 1.0 and True are one key; the first key given stays.
    d = {1: "int"}
    d[1.0] = "float"
    d[True] = "bool"
    e = {True: "x"}
    e[1] = "y"
    return [repr(d), repr(e), len(d), {1: "a", "1": "b"}[1]]


def keys_none_and_floats():
    d = {None: 0, 2.5: "half", -1: "minus"}
    return [repr(d), d[None], d[2.5], list(d.keys()), list(d.values())]


def keys_tuple_keys():
    grid = {(0, 0): "x", (0, 1): "o"}
    grid[(1, 1)] = "x"
    hits = [cell for cell, mark in grid.items() if mark == "x"]
    return [repr(grid), grid[(0, 1)], (0, 0) in grid, (2, 2) in grid, hits, repr(grid.get((5, 5), "-"))]


def keys_order_kept():
    # Insertion order, even for ints a plain object would sort first.
    d = {"b": 1}
    d[10] = 2
    d[2] = 3
    d["a"] = 4
    return [list(d), repr(d)]


def keys_methods():
    d = {1: "a", 2: "b", 3: "c"}
    out = [d.get(1), d.get(9), d.get(9, "z"), d.pop(2), repr(d)]
    out.append(d.setdefault(4, "d"))
    out.append(d.setdefault(1, "zz"))
    d.update({5: "e"})
    d.update([(6, "f")])
    out.append(d.popitem())
    c = d.copy()
    c[7] = "g"
    out += [repr(d), repr(c), list(d.items()), repr(dict.fromkeys([1, 2], 0))]
    return out


def keys_comprehension(xs):
    squares = {x: x * x for x in xs}
    inverted = {v: k for k, v in squares.items()}
    return [repr(squares), repr(inverted), squares == {x: x * x for x in xs}]


def keys_counting(xs):
    counts = Counter(xs)
    groups = defaultdict(list)
    for x in xs:
        groups[x % 3].append(x)
    return [repr(counts), counts.most_common(1), counts[xs[0]], repr(dict(groups)), sorted(groups)]


def keys_equality():
    return [{1: "a"} == {1.0: "a"}, {1: "a"} == {"1": "a"}, {(1, 2): 0} == {(1, 2): 0}, {True: 1} == {1: 1}]


def keys_unpack():
    a = {1: "a", "k": "v"}
    b = {**a, 2: "b"}
    return [repr(b), repr(dict(a, extra=1)), repr({**a, 1: "z"})]


def keys_build(pairs):
    return repr(dict(pairs))


def keys_bad_key():
    return {[1]: 2}


def keys_missing_int():
    return {1: "a"}[2]


def keys_as_str():
    return [str({1: "a", None: "n", (1, "x"): 2}), f"{ {2: 1} }"]


def keys_iterate():
    d = {3: "c", 1: "a"}
    total = 0
    for k in d:
        total += k
    return [total, max(d), min(d), sum(d), list(reversed(list(d))), [k * 2 for k in d]]


def keys_match(which):
    data = [{1: "one", None: "nothing", "k": "v"}, {2: "two"}, {"x": 1}][which]
    match data:
        case {1: one, None: n, **rest}:
            return [one, n, repr(rest)]
        case {2: two}:
            return two
        case _:
            return "other"


def field(row, which):
    if which == "name":
        return row["name"]
    return row["price"]


def ends(xs):
    return [xs[0], xs[-1]]


def colour(i):
    colours = ["red", "green"]
    if i == 0:
        return colours[0]
    if i == 1:
        return colours[-1]
    return colours[2]


def mean_of(xs):
    return sum(xs) / len(xs)


def shown_floats(n):
    half = n / 2
    total = 0.0
    for i in range(n):
        total += i
    return [
        str(half), str(total), f"{half}|{half:>6}|{half:,}|{half!r}", str(n * 1.0), str(n // 2),
        str(round(half)), str(round(half, 1)), str(mean_of([n, n])), repr(n / 1), str(-(n / 2)),
    ]


def cents(amount, sign="$"):
    return f"{sign}{amount:.2f}"


SHOWN = {"money": cents, "share": lambda part, whole: f"{part / whole:.0%}", "plain": "text"}


def shown_as(name):
    return SHOWN[name](3)


def held_functions(rows):
    columns = [{"key": "a", "format": cents}, {"key": "b"}, {"key": "a", "format": lambda value: value * 2}]
    return [
        [column["format"](row[column["key"]]) if column.get("format") else row[column["key"]] for column in columns]
        for row in rows
    ] + [SHOWN["share"](1, 4), SHOWN["money"](2, "€")]
