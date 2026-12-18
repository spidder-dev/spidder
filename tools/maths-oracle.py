#!/usr/bin/env python3
"""Write the answers spidder's compiled math helpers must give, from CPython.

Runs every case below on tests/fixtures/parts/maths.py in CPython, and writes
what each returned, or the exception it raised and its message.
tests/maths.mjs then runs the same calls on what spidder compiled.

    python3 tools/maths-oracle.py          # rewrite the answers
    python3 tools/maths-oracle.py --check  # fail if they are out of date

JSON has no inf or nan: in arguments and answers they are {"float": "inf"}.
"""

import importlib.util
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "tests" / "fixtures" / "parts" / "maths.py"
OUT = ROOT / "tests" / "fixtures" / "data" / "maths-oracle.json"

INF, NINF, NAN = {"float": "inf"}, {"float": "-inf"}, {"float": "nan"}

# (function, arguments).
CASES = [
    ("constants", []), ("shown", [INF]), ("shown", [NINF]), ("shown", [NAN]), ("shown", [1.5]),
    ("in_list", [INF]), ("in_list", [NAN]),
    ("ceil", [2.1]), ("ceil", [-0.5]), ("ceil", [3]), ("ceil", [True]), ("ceil", [INF]), ("ceil", [NAN]),
    ("ceil", ["a"]), ("ceil", [None]), ("ceil", [[1]]),
    ("floor", [2.9]), ("floor", [-0.5]), ("floor", [-2]), ("floor", [NINF]), ("floor", [NAN]), ("floor", ["2"]),
    ("trunc", [-2.7]), ("trunc", [2.7]), ("trunc", [INF]), ("trunc", [NAN]), ("trunc", ["a"]),
    ("fabs", [-3]), ("fabs", [-0.5]), ("fabs", [NINF]), ("fabs", ["a"]),
    ("copysign", [3, -1]), ("copysign", [-3, 2]), ("copysign", [1, -0.0]), ("copysign", [INF, -1]), ("copysign", ["a", 1]),
    ("fmod", [7, 3]), ("fmod", [-7, 3]), ("fmod", [7, -3]), ("fmod", [5.5, 2]), ("fmod", [1, 0]), ("fmod", [INF, 1]),
    ("fmod", [1, INF]), ("fmod", [NAN, 0]), ("fmod", [1, "a"]),
    ("isfinite", [1]), ("isfinite", [INF]), ("isfinite", [NAN]), ("isfinite", ["a"]),
    ("isinf", [NINF]), ("isinf", [NAN]), ("isinf", [1e308]), ("isnan", [NAN]), ("isnan", [0]), ("isnan", [None]),
    ("close", [1, 1.0000000001]), ("close", [0.1 + 0.2, 0.3]), ("close", [0, 1e-10]), ("close", [INF, INF]),
    ("close", [INF, NINF]), ("close", [NAN, NAN]), ("close", ["a", 1]),
    ("close_within", [0, 1e-10, 1e-09, 1e-09]), ("close_within", [100, 101, 0.01, 0]), ("close_within", [100, 102, 0.01, 0]),
    ("close_within", [1, 2, -1, 0]), ("close_within", [1, 2, 0, -1]),
    ("gcd_of", [12, 18, 24]), ("gcd_of", [-4, 6, 0]), ("gcd_of", [0, 0, 0]), ("gcd_of", [2.5, 1, 1]), ("gcd_of", ["a", 1, 1]),
    ("gcd_of", [True, 4, 6]), ("gcd_none", []), ("lcm_of", [4, 6]), ("lcm_of", [-4, 6]), ("lcm_of", [0, 5]), ("lcm_of", [2.0001, 1]),
    ("fact", [0]), ("fact", [1]), ("fact", [10]), ("fact", [18]), ("fact", [True]), ("fact", [-1]), ("fact", [2.5]), ("fact", ["3"]),
    ("choose", [5, 2]), ("choose", [52, 5]), ("choose", [5, 7]), ("choose", [5, 0]), ("choose", [-1, 2]), ("choose", [3, -1]),
    ("choose", [60, 30]), ("choose", [2.5, 1]),
    ("arrange", [5, 2]), ("arrange", [5, 7]), ("arrange", [3, -1]), ("arrange", [-3, 1]), ("arrange_all", [5]), ("arrange_all", [-1]),
    ("isqrt", [0]), ("isqrt", [10]), ("isqrt", [16]), ("isqrt", [99999999]), ("isqrt", [-1]), ("isqrt", [2.5]),
    ("product", [[2, 3, 4]]), ("product", [[]]), ("product", [[1.5, 2]]), ("product", [[2, "a"]]), ("product", [5]),
    ("product", ["ab"]), ("product_from", [[2, 3], 2]), ("product_from", [[2], "x"]),
    ("hypot", [3, 4, 12]), ("hypot", [1, 1, 1]), ("hypot", [INF, NAN, 1]), ("hypot", [NAN, 1, 1]), ("hypot", ["a", 1, 1]),
    ("hypot", [1e200, 1e200, 0]), ("hypot_none", []),
    ("dist", [[0, 0], [3, 4]]), ("dist", [[1, 2, 3], [4, 6, 3]]), ("dist", [[1], [1, 2]]), ("dist", [[1], "a"]), ("dist", [1, [1]]),
    ("root", [16]), ("root", [2]), ("root", [0.25]), ("root", [-1]), ("root", [-1e-07]), ("root", [-1e16]), ("root", [-0.5]),
    ("root", [INF]), ("root", [NAN]), ("root", ["a"]), ("root", [True]),
    ("cbrt", [27]), ("cbrt", [-8]), ("cbrt", [2]),
    ("exp", [0]), ("exp", [1]), ("exp", [-1]), ("exp", [709]), ("exp", [1000]), ("exp", [NINF]), ("exp", [INF]),
    ("exp2", [10]), ("exp2", [0.5]), ("exp2", [2000]), ("expm1", [1e-10]), ("expm1", [1]), ("expm1", [1000]),
    ("log", [1]), ("log", [math.e]), ("log", [10]), ("log", [0]), ("log", [-1]), ("log", [INF]), ("log", [NAN]), ("log", ["a"]),
    ("log_base", [8, 2]), ("log_base", [100, 10]), ("log_base", [1000, 10]), ("log_base", [81, 3]), ("log_base", [2, 0.5]),
    ("log_base", [10, 1]), ("log_base", [8, 0]), ("log_base", [0, 2]), ("log_base", [1, 1]),
    ("log2", [8]), ("log2", [1024]), ("log2", [3]), ("log2", [0]), ("log2", [-2]),
    ("log10", [1000]), ("log10", [2]), ("log10", [1e-05]), ("log10", [0]),
    ("log1p", [1e-10]), ("log1p", [1]), ("log1p", [-1]), ("log1p", [-2.5]),
    ("power", [2, 10]), ("power", [2, 0.5]), ("power", [2, -1]), ("power", [-8, 3]), ("power", [-8, 1 / 3]), ("power", [0, -1]),
    ("power", [0, 0]), ("power", [1, NAN]), ("power", [NAN, 0]), ("power", [-1, INF]), ("power", [2, -1100]), ("power", [10, 400]),
    ("power", [INF, -1]), ("power", [0, NINF]), ("power", [NAN, 1]), ("power", ["a", 1]),
    ("sin", [0]), ("sin", [1]), ("sin", [math.pi / 6]), ("sin", [100]), ("sin", [INF]), ("sin", [NAN]),
    ("cos", [0]), ("cos", [1]), ("cos", [math.pi]), ("cos", [NINF]),
    ("tan", [0.5]), ("tan", [1]), ("tan", [INF]),
    ("asin", [0.5]), ("asin", [1]), ("asin", [2]), ("asin", [-1.5]),
    ("acos", [0.5]), ("acos", [-1]), ("acos", [2]),
    ("atan", [1]), ("atan", [INF]), ("atan", ["a"]),
    ("atan2", [1, 1]), ("atan2", [0, -0.0]), ("atan2", [-1, -1]), ("atan2", [0, 0]), ("atan2", ["a", 1]),
    ("sinh", [1]), ("sinh", [1000]), ("cosh", [1]), ("cosh", [-1000]), ("tanh", [0.5]), ("tanh", [1000]),
    ("asinh", [1]), ("acosh", [2]), ("acosh", [0]), ("acosh", [1]), ("atanh", [0.5]), ("atanh", [1]), ("atanh", [-2]),
    ("degrees", [math.pi]), ("degrees", [1]), ("degrees", ["a"]), ("radians", [180]), ("radians", [45]), ("radians", [None]),
    ("disc", [2]), ("disc", [0.5]), ("disc", ["a"]), ("shadowed", [1]),
]


def decode(value):
    if isinstance(value, dict) and set(value) == {"float"}:
        return float(value["float"])
    if isinstance(value, list):
        return [decode(item) for item in value]
    return value


def encode(value):
    if isinstance(value, float) and not math.isfinite(value):
        return {"float": "nan" if math.isnan(value) else ("inf" if value > 0 else "-inf")}
    if isinstance(value, (list, tuple)):
        return [encode(item) for item in value]
    return value


def answers():
    spec = importlib.util.spec_from_file_location("maths", SOURCE)
    maths = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(maths)
    out = []
    for name, args in CASES:
        case = {"call": name, "args": args}
        try:
            case["ok"] = encode(getattr(maths, name)(*decode(json.loads(json.dumps(args)))))
        except Exception as error:  # noqa: BLE001 - the exception is the answer
            case["error"] = type(error).__name__
            case["message"] = str(error)
        out.append(case)
    return {"python": sys.version.split()[0], "cases": out}


def main():
    text = json.dumps(answers(), indent=1) + "\n"
    if "--check" in sys.argv:
        current = OUT.read_text() if OUT.exists() else ""
        # The CPython version may differ; the answers may not.
        strip = lambda data: {**json.loads(data), "python": None}  # noqa: E731
        if not current or strip(current) != strip(text):
            sys.exit(f"{OUT.relative_to(ROOT)} is out of date: run python3 tools/maths-oracle.py")
        return
    OUT.write_text(text)
    print(f"wrote {len(CASES)} answers to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
