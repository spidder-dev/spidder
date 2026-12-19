"""Python's re module, in helpers, imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception with the same message. A Match is shown by what it holds, as
CPython gives iterators of them as lists here. Plain Python: nothing here
imports spidder. Both ways to import are used.
"""

import re
from re import findall, fullmatch, search, split, sub

WORD = re.compile(r"(?P<word>\w+)")


def shown(m):
    if m is None:
        return None
    return [m.group(0), list(m.groups()), m.groupdict(), list(m.span()), m.start(), m.end(), m.lastindex, m.lastgroup]


def searched(pattern, text, flags):
    return shown(search(pattern, text, flags))


def matched(pattern, text):
    return shown(re.match(pattern, text))


def whole(pattern, text):
    return shown(fullmatch(pattern, text))


def found(pattern, text, flags):
    return findall(pattern, text, flags)


def every(pattern, text):
    return [shown(m) for m in re.finditer(pattern, text)]


def replaced(pattern, repl, text, count):
    return sub(pattern, repl, text, count=count)


def replaced_n(pattern, repl, text):
    return list(re.subn(pattern, repl, text))


def replaced_by(pattern, text):
    return sub(pattern, lambda m: f"[{m.group(0).upper()}]", text)


def double(m):
    return m.group(0) * 2


def replaced_by_helper(pattern, text):
    return re.sub(pattern, double, text)


def split_up(pattern, text, maxsplit):
    return split(pattern, text, maxsplit=maxsplit)


def escaped(text):
    return re.escape(text)


def compiled(pattern, flags):
    p = re.compile(pattern, flags)
    return [p.pattern, p.flags, p.groups, {**p.groupindex}, str(p)]


def with_pattern(text):
    m = WORD.search(text)
    return [WORD.findall(text), WORD.sub(r"<\g<word>>", text), WORD.split(text, 1), m["word"], m[0], m.group("word", 1),
            str(m), WORD.fullmatch(text) is None, [x.span() for x in WORD.finditer(text)], WORD.match(text, 2).group()]


def from_pos(text, pos, endpos):
    return shown(WORD.search(text, pos, endpos))


def match_parts(pattern, text):
    m = re.search(pattern, text)
    return [m.group(), m.group(1, 2), list(m.groups("-")), m.groupdict("?"), m.expand(r"\2:\1"), list(m.span(2)), m.end(1)]


def group_error(group):
    m = re.search(r"(?P<a>x)", "x")
    return m.group(group)


def bad(pattern):
    try:
        made = re.compile(pattern)
        return f"compiled {made.groups}"
    except re.error as e:
        return f"error: {e}"


def bad_template(pattern, repl):
    try:
        return re.sub(pattern, repl, "abc")
    except re.PatternError as e:
        return f"PatternError: {e}"


def flag_values():
    return [re.I, re.IGNORECASE, re.M, re.S, re.X, re.A, re.U, re.NOFLAG, re.I | re.M, str(re.compile("a", re.I | re.M))]


def flag_errors(which):
    if which == 1:
        return re.search(re.compile("a"), "a", re.I)
    if which == 2:
        return re.compile("a", re.L)
    if which == 3:
        return re.search("a", 5)
    return re.compile("a", re.A | re.U)


def slugify(title):
    """A helper as an app writes one."""
    words = re.findall(r"[a-z0-9]+", title.lower())
    return "-".join(words)


def is_email(text):
    """A helper as an app writes one."""
    return re.fullmatch(r"[\w.+-]+@[\w-]+(\.[\w-]+)+", text) is not None
