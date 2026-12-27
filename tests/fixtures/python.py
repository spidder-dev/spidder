"""Everyday Python inside a component: arithmetic, builtins, string and
dict methods, slices, comprehensions, unpacking and format specs.
tests/browser/python.html checks every line against what CPython prints
for the same code, before and after each button (tools/python-oracle.py
runs this file in CPython).

JavaScript has one number type, so whole-valued floats would show as `4`,
not `4.0`: the values here avoid them.
"""

from parts.fmt import SEP, money
from spidder import button, component, div, li, p, state, ul

UNITS = ["kg", "g"]
LIMIT: int = 3
MOST = "at most " f"{LIMIT}" " kg"


def initials(name):
    """Constants and helpers live at the top of a file, as in Python."""
    words = name.split()
    letters = [word[0].upper() for word in words]
    return "".join(letters)


def shout(text, mark="!"):
    """Names can be assigned again, parameters included."""
    text = text.strip()
    loud = text.upper()
    loud = loud.replace(" ", "_")
    return loud + mark


def clamp(value, low=0, *, high=LIMIT):
    return max(low, min(value, high))


def pairs_total(pairs):
    """A loop target taken apart in two levels."""
    total = 0
    for i, (a, b) in enumerate(pairs):
        total += i * a + b
    return total


def split_first(words):
    first, *rest = words
    return f"{first}|{rest}"


def bracketed(count):
    """Strings beside each other are one, with an f-string among them or not."""
    return "<" f"{count}" "|" "|" f"{count + 1}" ">"


def longest(words):
    if (n := max(len(word) for word in words)) > 4:
        return f"long:{n}"
    return f"short:{n}"


@component
def Python():
    n, set_n = state(7)
    price, set_price = state(1234.5)
    name, set_name = state("  ada lovelace ")
    tags, set_tags = state(["ui", "python", "fast"])
    scores, set_scores = state({"ada": 3, "grace": 5})
    at, set_at = state(0)
    return div(
        p(f"{n - 2} {n * 3} {n / 2} {n // 2} {-n // 2} {n % 3} {-n % 3} {n ** 2} {-n}", className="arith"),
        p(f"{'ab' * n} {[0] * 2}", className="repeat"),
        p(f"{price:,.2f}|{n:05d}|{n:>4}|{'x':*^5}|{price:.1e}|{0.125:.2f}|{n / 8:.1%}|{name!r}", className="format"),
        p(f"{n=} {n = :>4} {n - 2=:03d} {(at)=} { tags[at] = }", className="documented"),
        p(f"{name=} {name=!s} {name=:} {name=!r:>20} {len('ab') = } {n / 2=} {{n=}} {n==7}", className="documented-as"),
        p(str(round(2.5)) + " " + str(round(3.5)) + " " + str(round(price / 7, 1)) + " " + str(abs(-n)), className="round"),
        p(f"{min(tags)} {max(n, 10)} {sum([n, 3])} {len(range(n))} {any([0, n])} {all([n, ''])}", className="builtins"),
        p(f"{int('42') + n} {float('2.5') * 3} {str(n) + '!'} {bool(n)} {int(-3.9)}", className="convert"),
        p(f"[{name.strip().title()}] [{name.upper().strip()}] {name.split()} {'-'.join(tags)}", className="strings"),
        p(f"{name.strip().replace('a', 'A', 1)} {tags[0].startswith('u')} {name.find('l')} {str(n).zfill(3)}", className="more"),
        p(f"{tags[1:]} {tags[::-1]} {tags[-1][:2]} {name.strip()[::2]}", className="slices"),
        p(f"{scores.get('ada')} {scores.get('alan', 0)} {list(scores.keys())} {sorted(scores.values())}", className="dicts"),
        p(f"{tags[at]} {tags[at - 1]}", className="index"),
        ul([li(f"{i}:{tag}", key=tag) for i, tag in enumerate(tags, 1)], className="enum"),
        ul([li(f"{who}={score}", key=who) for who, score in scores.items() if score > 1], className="items"),
        ul([li(f"{a}{b}", key=a) for a, b in zip(tags, range(10))], className="zip"),
        p(", ".join([f"{i * i}" for i in range(1, 4)]), className="squares"),
        p(f"{sum(len(t) for t in tags)} {any(t.startswith('n') for t in tags)} {', '.join(t.upper() for t in tags)}", className="generators"),
        p(f"{ {t: len(t) for t in tags} } {[(i, t) for i in range(2) for t in tags if i < len(t) - 2]}", className="comprehensions"),
        p(f"{[*tags, n]} {(*tags[:1], n)} {pairs_total([[n, 1], [2, 3]])} {split_first(tags)} {longest(tags)}", className="unpacking"),
        ul([li(f"{t}{i}", key=f"{t}{i}") for t in tags for i in range(2) if i < n % 3], className="product"),
        ul([li(f"{i}:{a}-{b}", key=f"{i}{a}") for i, (a, b) in enumerate(zip(tags, range(9)))], className="nested"),
        ul([li("first")] + [li(t, key=t) for t in tags], className="joined"),
        ul((li(t, key=t) for t in tags if len(t) > 2), className="generated"),
        p(initials(name) + SEP + money(price) + SEP + money(n, 0) + SEP + UNITS[at % 2], className="helpers"),
        p(f"{clamp(n)} {clamp(-n, high=9)} {clamp(n, 5, high=6)} {LIMIT}", className="clamp"),
        p(shout(name) + " " + shout(tags[at], mark="?"), className="shout"),
        # A plain string before, between and after f-strings, in text and in a class.
        p("n is " f"{n}", className="plain-before"),
        p(f"{n}" " and " f"{at}", className="plain-between"),
        p(f"{n} " "in all", className="plain-after"),
        p("[" f"{n:03d}" "] " "{n} " f"{name!r}" r" \d" "", className="plain-around"),
        p(bracketed(n) + " " + MOST, className="plain-helper"),
        p("classes", id="class-before", className="grid h-40 " f"{'glow' if n > 8 else 'dim'}"),
        p("classes", id="class-between", className=f"{'glow' if n > 8 else 'dim'}" " grid " f"at-{at}"),
        p("classes", id="class-after", className=f"{'glow' if n > 8 else 'dim'} " "h-40"),
        button("more", className="more-n", on_click=lambda: set_n(n + 2)),
        button("next", className="next", on_click=lambda: set_at((at + 1) % len(tags))),
        button("tag", className="add-tag", on_click=lambda: set_tags(tags + ["new"])),
        button("rename", className="rename", on_click=lambda: set_name("grace " f"{n}" " b. " f"{at}" " hopper")),
    )
