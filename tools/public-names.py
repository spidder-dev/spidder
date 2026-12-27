"""List everything an app, a script or an editor can depend on: docs/PUBLIC.md.

The names to import with what they take, the commands with their options, the
settings, the environment variables and the problem codes are read from the
source, one to a line, so a pull request that takes one away shows it.
STABILITY.md says when that is allowed.

    python3 tools/public-names.py            # write docs/PUBLIC.md
    python3 tools/public-names.py --check    # fail if it isn't current

Python's standard library is enough, and nothing needs building first.
"""

import ast
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/PUBLIC.md"
RUST = ROOT / "crates/spidder-compiler/src"
UI = ROOT / "crates/spidder-compiler/library/spidder_ui.py"

HEAD = """# What you can depend on

Every name, command, setting and problem code of spidder that an app, a
script or an editor can use. [STABILITY.md](../STABILITY.md) says what is
promised about them: none is taken away without a warning first.

An argument with `=` can be left out. This page is made from the source by
`python3 tools/public-names.py`; don't edit it by hand.
"""


def rust_source():
    """The compiler's source by file, without comments and unit tests."""
    files = {}
    for path in sorted(RUST.rglob("*.rs")):
        text = path.read_text(encoding="utf-8").split("\n#[cfg(test)]\nmod ")[0]
        files[path] = re.sub(r"(?m)^\s*//.*$", "", text)
    return files


def exported(tree):
    """The names in a module's `__all__`, or without one those with no underscore in front."""
    for node in tree.body:
        if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", None) == "__all__":
            return ast.literal_eval(node.value)
    names = []
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            names.append(node.name)
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            names += [target.id for target in targets if isinstance(target, ast.Name)]
    return [name for name in names if not name.startswith("_")]


def signature(function, skip=0):
    """A function as it is called: `navigate(path, *, replace=)`."""
    args = function.args
    given = (args.posonlyargs + args.args)[skip:]
    optional = len(given) - len(args.defaults)
    parts = [arg.arg + ("=" if at >= optional else "") for at, arg in enumerate(given)]
    if args.vararg:
        parts.append("*" + args.vararg.arg)
    elif args.kwonlyargs:
        parts.append("*")
    parts += [arg.arg + ("" if default is None else "=") for arg, default in zip(args.kwonlyargs, args.kw_defaults)]
    if args.kwarg:
        parts.append("**" + args.kwarg.arg)
    return f"{function.name}({', '.join(parts)})"


def members(node):
    """A class, then each public thing it has: `Element.text`."""
    yield node.name
    for item in node.body:
        if isinstance(item, ast.AnnAssign) and not item.target.id.startswith("_"):
            yield f"{node.name}.{item.target.id}"
        elif isinstance(item, ast.FunctionDef) and not item.name.startswith("_"):
            decorators = [getattr(decorator, "id", None) for decorator in item.decorator_list]
            called = item.name if "property" in decorators else signature(item, skip=0 if "staticmethod" in decorators else 1)
            yield f"{node.name}.{called}"


def names(*paths):
    """What the module in the first file exports; the others are where it gets it from."""
    trees = [ast.parse(path.read_text(encoding="utf-8")) for path in paths]
    defined = {}
    for tree in reversed(trees):
        for node in tree.body:
            if isinstance(node, ast.FunctionDef):
                defined[node.name] = [signature(node)]
            elif isinstance(node, ast.ClassDef):
                defined[node.name] = list(members(node))
            elif isinstance(node, ast.Assign) and isinstance(node.value, ast.Call):
                # `post = _sender("post")`: it is called as the function `_sender` returns.
                makers = [made for made in tree.body if getattr(made, "name", None) == getattr(node.value.func, "id", "")]
                inner = [made for maker in makers for made in maker.body if isinstance(made, ast.FunctionDef)]
                if inner:
                    inner[-1].name = node.targets[0].id
                    defined[node.targets[0].id] = [signature(inner[-1])]
    return sorted((line for name in exported(trees[0]) for line in defined.get(name, [name])), key=str.lower)


def commands():
    """Each command and each of its options, from the usage text."""
    usage = re.search(r'const USAGE: &str = "(.*?)";', (RUST / "cli/mod.rs").read_text(encoding="utf-8"), re.S).group(1)
    found, command = [], None
    for line in usage.splitlines()[1:]:
        # What it takes, then its description after a wide gap.
        takes = "" if line.startswith(" " * 40) else re.split(r"\s{3,}", line.strip())[0]
        start = re.match(r"  spidder (\S+)", line)
        if start:
            command = f"spidder {start.group(1)}"
            found.append(command)
        for option in re.findall(r"(?<![\w-])--?[a-z][a-z-]*", takes):
            if f"{command} {option}" not in found and command != f"spidder {option}":
                found.append(f"{command} {option}")
    return found


def settings(source):
    """Each key read from `[tool.spidder]`."""
    read = r'\bsetting\("([a-z-]+)"|\bsetting(?:_list)?_in\(\s*&?\w+,\s*"([a-z-]+)"|\bstring_in\(\s*&?\w+,\s*"tool\.spidder",\s*"([a-z-]+)"'
    return sorted({next(filter(None, match)) for text in source.values() for match in re.findall(read, text)})


def variables(source):
    return sorted({name for text in source.values() for name in re.findall(r'"(SPIDDER_[A-Z_]+)"', text)})


def codes(source):
    """The codes of `spidder check --json`: errors, then warnings."""
    kinds = source[RUST / "error.rs"].split("pub enum ErrorKind {", 1)[1].split("\n}", 1)[0]
    variants = re.findall(r"(?m)^    ([A-Z]\w*)(?: \{|\(|,)", kinds)
    errors = [re.sub(r"(?<!^)([A-Z])", r"-\1", variant).lower() for variant in variants]
    warnings = {code for text in source.values() for code in re.findall(r'\bcode: "([a-z][a-z-]*)"', text)}
    return sorted(errors), sorted(warnings)


def sections():
    source = rust_source()
    errors, warnings = codes(source)
    package = ROOT / "python/spidder"
    return {
        "Names from `spidder`": names(package / "__init__.py", package / "elements.py", package / "reactive.py"),
        "Names from `spidder.ui`": names(UI),
        "Names from `spidder.testing`": names(package / "testing.py"),
        "Names from `spidder.server`": names(package / "server.py"),
        "Commands": commands(),
        "Settings under `[tool.spidder]`": settings(source),
        "Environment variables": variables(source),
        "Codes of errors": errors,
        "Codes of warnings": warnings,
        "In a release bundle, for JavaScript": ["effect", "mount", "signal"],
    }


def page(found):
    parts = [HEAD]
    for title, lines in found.items():
        if not lines:
            raise SystemExit(f"tools/public-names.py found nothing for {title}: the source it reads has changed shape")
        parts.append(f"## {title}\n\n```text\n" + "\n".join(lines) + "\n```\n")
    return "\n".join(parts)


def listed(text):
    """The lines of a page, each with the section it is in."""
    return {
        (title, line)
        for title, body in re.findall(r"(?ms)^## (.*?)\n\n```text\n(.*?)\n```$", text)
        for line in body.splitlines()
    }


def check(now):
    """0 if the page is current; otherwise say what is gone and what is new."""
    before = PAGE.read_text(encoding="utf-8") if PAGE.exists() else ""
    if before == now:
        print(f"docs/PUBLIC.md is current: {len(listed(now))} names")
        return 0
    gone, new = listed(before) - listed(now), listed(now) - listed(before)
    for title, line in sorted(gone):
        print(f"gone:  {line}    ({title})")
    for title, line in sorted(new):
        print(f"new:   {line}    ({title})")
    if gone:
        print("\nPeople may use what is gone, or an argument it took. It needs a warning first: STABILITY.md.")
    print("\ndocs/PUBLIC.md isn't current. Write it again: python3 tools/public-names.py")
    return 1


if __name__ == "__main__":
    made = page(sections())
    if "--check" in sys.argv[1:]:
        sys.exit(check(made))
    PAGE.write_text(made, encoding="utf-8")
    print(f"wrote docs/PUBLIC.md: {len(listed(made))} names")
