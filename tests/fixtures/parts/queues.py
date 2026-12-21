"""collections.deque, named tuples and functools.partial, as helpers: tools/stdlib-oracle.py runs each in CPython."""

import collections
import functools
from collections import deque, namedtuple
from functools import partial
from typing import NamedTuple

Card = namedtuple("Card", "rank suit")
Pair = collections.namedtuple("Pair", ["left", "right"], defaults=(0,))


class Point(NamedTuple):
    x: int
    y: int = 0

    def size(self):
        return abs(self.x) + abs(self.y)


def reachable(edges, start):
    seen = [start]
    queue = deque([start])
    while queue:
        node = queue.popleft()
        for after in edges.get(node, []):
            if after not in seen:
                seen.append(after)
                queue.append(after)
    return seen


def window_sums(items, size):
    window = deque(maxlen=size)
    sums = []
    for item in items:
        window.append(item)
        if len(window) == size:
            sums.append(sum(window))
    return sums


def turned(items, steps):
    line = deque(items)
    line.appendleft(0)
    line.rotate(steps)
    line.extendleft([7, 8])
    last = line.pop()
    first = line.popleft()
    return [repr(line), last, first, len(line), list(line), 8 in line, line[0], line[-1]]


def bounded(items, size):
    line = deque(items, size)
    line.append(99)
    line.extend([100, 101])
    return [repr(line), line.maxlen, list(line), repr(line.copy()), line == deque(list(line)), line == list(line)]


def changed(items):
    line = deque(items)
    line.remove(items[0])
    line.insert(1, "in")
    line.reverse()
    return [repr(line), line.count("in"), line.index("in"), repr(line + deque([1]))]


def emptied(items):
    line = deque(items)
    line.clear()
    return line.pop()


def made(items, size):
    return repr(deque(items, size))


def cards(rank, suit):
    card = Card(rank, suit)
    pair = Pair(1)
    first, second = card
    return [
        repr(card), card.rank, card[1], first + second, repr(pair), pair.right, list(Pair._fields),
        repr(card._replace(suit="hearts")), card._asdict(), len(pair), Card(rank, suit) == card,
        repr(sorted([Pair(2, 1), Pair(1, 5)])), repr(Card._make([rank, suit])), card == (rank, suit),
    ]


def points(x, y):
    point = Point(x, y)
    left, right = point
    return [
        repr(point), point.x, point[1], point.size(), repr(point._replace(x=5)), point._asdict(), list(Point._fields),
        repr(Point._make([1, 2])), point == Point(x, y), point < Point(x + 1, 0), left * right, repr(Point(3)),
        hash(point) == hash(Point(x, y)), len({point: 1, Point(x, y): 2}), list(point), str(point),
    ]


def made_from(items):
    return repr(Point._make(items))


def power(base, exponent=2):
    return base**exponent


def joined(left, right):
    return left + right


def apart(a, b):
    return abs(a - b)


def between(low, middle, high=10):
    return [low, middle, high]


def partials(items):
    def add(a, b):
        return a + b

    return [
        list(map(partial(power, exponent=3), items)),
        list(map(functools.partial(power, 2), items)),
        list(map(partial(joined, "n"), ["a", "b"])),
        list(map(partial(joined, right="!"), ["a", "b"])),
        sorted(items, key=partial(apart, 4)),
        list(map(partial(add, 10), items)),
        list(map(partial(between, middle=5), items)),
        list(map(partial(between, 0, high=1), items)),
    ]
