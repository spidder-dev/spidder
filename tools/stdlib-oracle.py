#!/usr/bin/env python3
"""Write the answers spidder's standard-library helpers must give, from CPython.

Runs every case below on its module's helpers (tests/fixtures/parts/maths.py
for math, randoms.py for random, jsons.py for json, dates.py for datetime, counters.py for collections, iters.py for itertools, stats.py for statistics, patterns.py for re,
clocks.py for time, uuid and zoneinfo, queues.py for deque, named tuples and partial) in CPython, and writes what each returned,
or the exception it raised and its message. tests/stdlib.mjs then runs the
same calls on what spidder compiled.

    python3 tools/stdlib-oracle.py          # rewrite the answers
    python3 tools/stdlib-oracle.py --check  # fail if they are out of date

JSON has no inf or nan: in arguments and answers they are {"float": "inf"}.
"""

import importlib.util
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PARTS = ROOT / "tests" / "fixtures" / "parts"
OUT = ROOT / "tests" / "fixtures" / "data" / "stdlib-oracle.json"

INF, NINF, NAN = {"float": "inf"}, {"float": "-inf"}, {"float": "nan"}

# For math: (function, arguments).
MATH = [
    ("constants", []), ("shown", [INF]), ("shown", [NINF]), ("shown", [NAN]), ("shown", [1.5]),
    ("in_list", [INF]), ("in_list", [NAN]),
    # Floats below 1e-4 are written with an exponent, as Python's repr() writes them.
    ("shown", [0.00001]), ("shown", [1.5e-07]), ("shown", [0.0001]), ("shown", [-2.5e-05]), ("shown", [9.99e-05]),
    ("shown", [1e-100]), ("shown", [5e-324]), ("shown", [0.000123456789]), ("shown", [0.001]), ("in_list", [1e-05]),
    ("in_fstring", [0.00002]), ("in_fstring", [-0.5]),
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

# For random: each helper seeds first, so the answers are CPython's numbers.
BIG = 2**40 + 5
RANDOM = [
    ("floats", [0, 3]), ("floats", [1, 3]), ("floats", [42, 5]), ("floats", [-7, 2]), ("floats", [BIG, 2]),
    ("floats", [True, 2]), ("floats", [12345678901234, 2]), ("floats", [4294967295, 1]), ("floats", [4294967296, 1]),
    ("floats", [2.0, 1]), ("floats", [2.5, 1]), ("floats", ["a", 1]),
    ("words", [5]), ("words", [99]),
    ("bits", [3, 0]), ("bits", [3, 1]), ("bits", [3, 31]), ("bits", [3, 32]), ("bits", [3, 33]), ("bits", [3, 53]),
    ("bits", [3, -1]), ("bits", [3, 1.5]),
    ("ints", [1, 1, 6]), ("ints", [2, -10, 10]), ("ints", [3, 5, 5]), ("ints", [4, 0, 2**40]), ("ints", [5, 6, 1]),
    ("ints", [6, 1.5, 3]), ("ints", [7, 1, "6"]),
    ("below", [1, 10]), ("below", [2, 1]), ("below", [3, 1000003]), ("below", [4, 0]), ("below", [5, -5]), ("below", [6, 1.5]),
    ("stepped", [1, 0, 100, 7]), ("stepped", [2, 10, 0, -3]), ("stepped", [3, 3, 10, 1]), ("stepped", [4, 3, 3, 1]),
    ("stepped", [5, 0, 10, 0]), ("stepped", [6, 0, 10, -1]), ("stepped", [7, 0, 10, 2.5]),
    ("step_without_stop", [1, 10, 2]),
    ("picks", [1, ["a", "b", "c"]]), ("picks", [2, "xyz"]), ("picks", [3, []]), ("picks", [4, {"a": 1}]), ("picks", [5, 5]),
    ("shuffled", [1, [1, 2, 3, 4, 5, 6, 7, 8]]), ("shuffled", [2, []]), ("shuffled", [3, ["a"]]), ("shuffled", [4, "abc"]),
    ("sampled", [1, ["a", "b", "c", "d", "e"], 3]), ("sampled", [2, list(range(100)), 10]), ("sampled", [3, "abcdefgh", 8]),
    ("sampled", [4, [1, 2], 0]), ("sampled", [5, [1, 2], 3]), ("sampled", [6, [1, 2], -1]), ("sampled", [7, [1, 2], 1.5]),
    ("sampled", [8, [1, 2], "1"]), ("sampled", [9, list(range(30)), 6]),
    ("sampled_counts", [1, ["x", "y"], [3, 1], 4]), ("sampled_counts", [2, ["x", "y"], [1], 1]),
    ("sampled_counts", [3, ["x"], [1.5], 1]), ("sampled_counts", [4, ["x"], [-1], 1]), ("sampled_counts", [5, ["x", "y"], [50, 50], 6]),
    ("sampled_range", [1, 1000000, 5]), ("sampled_range", [2, 10, 10]),
    ("chosen", [1, ["a", "b", "c"], 5]), ("chosen", [2, "xy", 3]), ("chosen", [3, [], 1]), ("chosen", [4, ["a"], 0]),
    ("weighted", [1, ["a", "b", "c"], [1, 2, 7], 8]), ("weighted", [2, ["a", "b"], [0.5, 0.25], 4]), ("weighted", [3, ["a"], [0], 1]),
    ("weighted", [4, ["a", "b"], [1], 1]), ("weighted", [5, ["a"], [{"float": "inf"}], 1]), ("weighted", [6, [], [], 1]),
    ("cumulative", [1, ["a", "b", "c"], [1, 3, 10], 6]), ("both_weights", [1]), ("weights_as_k", [1]),
    ("uniforms", [1, 0, 10]), ("uniforms", [2, -1.5, 1.5]), ("uniforms", [3, 5, 5]), ("uniforms", [4, "a", "b"]),
    ("reseeded", [11]), ("dice", [7]), ("dice", [8]),
]

# For json: what dumps writes and what loads reads, errors and all.
NESTED = {"name": "Ada", "tags": ["a", "b"], "n": 3, "x": 2.5, "ok": True, "none": None, "deep": {"list": [1, [2, {}]], "empty": []}}
JSON = [
    ("dumped", [NESTED]), ("dumped", ["é😀\u007f\u0000\x1f \" \\ / \b\f\n\r\t"]), ("dumped", [[]]), ("dumped", [{}]),
    ("dumped", [0.1]), ("dumped", [1e-07]), ("dumped", [123456.789]), ("dumped", [-3]), ("dumped", [1.5e300]),
    ("dumped", [{"float": "inf"}]), ("dumped", [{"float": "-inf"}]), ("dumped", [{"float": "nan"}]), ("dumped", [None]),
    ("dumped", [True]), ("dumped", ["\ud83d"]), ("dumped", [1.0]), ("dumped", [12345678901234567890]),
    ("indented", [NESTED, 2]), ("indented", [NESTED, 0]), ("indented", [[1, [2]], -1]), ("indented", [[1, {"a": []}], "--"]),
    ("indented", [[], 4]), ("indented", [{}, 4]), ("indented", [[1], 1.5]), ("indented", [[1], True]),
    ("sorted_keys", [{"b": 1, "a": {"d": 2, "c": 3}, "B": 0}]),
    ("compact", [NESTED]), ("unicode", [{"é": "😀 \u007f \u0001"}]),
    ("strict", [[1, 2.5]]), ("strict", [[{"float": "inf"}]]), ("strict", [{"float": "-inf"}]), ("strict", [{"float": "nan"}]),
    ("everything", [{"b": ["é", 1], "a": {}}]),
    ("tuples", []), ("a_set", []), ("a_record", []), ("a_record_as_dict", []), ("circular", []),
    ("loaded", ['{"a": [1, 2.5, null, true, false], "b": {"c": "d"}}']), ("loaded", [" \n\t {\"a\" : 1 } \r\n"]),
    ("loaded", ["[]"]), ("loaded", ["{}"]), ("loaded", ['"\\u00e9\\ud83d\\ude00\\n\\/"']), ("loaded", ['"\\ud83d"']),
    ("loaded", ["-0"]), ("loaded", ["1E5"]), ("loaded", ["-1.5e-3"]), ("loaded", ["1e400"]), ("loaded", ["NaN"]),
    ("loaded", ["-Infinity"]), ("loaded", ["Infinity"]), ("loaded", ['{"a": 1, "a": 2}']), ("loaded", ['{"__proto__": 1}']),
    ("loaded", [""]), ("loaded", ["   "]), ("loaded", ["nul"]), ("loaded", ["-"]), ("loaded", ["01"]), ("loaded", ["1."]),
    ("loaded", [".5"]), ("loaded", ["[1,]"]), ("loaded", ['{"a":1,}']), ("loaded", ['{"a" 1}']), ("loaded", ["{a:1}"]),
    ("loaded", ['{"a":}']), ("loaded", ["["]), ("loaded", ["{"]), ("loaded", ['{"a":1']), ("loaded", ["[1 2]"]),
    ("loaded", ['"\t"']), ("loaded", ['"abc']), ("loaded", ['"\\']), ("loaded", ['"\\x"']), ("loaded", ['"\\u00zz"']),
    ("loaded", ['"\\ud83d\\u0041"']), ("loaded", ["﻿[]"]), ("loaded", ["[1] [2]"]), ("loaded", ["😀 x"]),
    ("loaded", ['["😀", 1,, 2]']), ("loaded", ["[\n  1,\n  2,,\n]"]), ("loaded", ["{\n\"a\": 1\n\"b\": 2}"]),
    ("loaded", [5]), ("loaded", [None]), ("loaded", ["true "]), ("loaded", ["[1, [2, [3, {\"x\": []}]]]"]),
    ("loaded_as", ['[1, "two"]']), ("caught", ["[1,"]), ("caught", ["[1]"]), ("caught_by_module", ["nope"]),
    ("caught_as_value_error", ["{\"a\" 1}"]), ("round_trip", [NESTED]), ("round_trip", [[1, "é", None, [2.5]]]),
    ("settings", ['{"theme": "dark"}']), ("settings", ["not json"]), ("settings", ['{"size": 20, "theme": "blue"}']),
]

# For datetime: dates are not JSON, so the helpers give repr() or str().
DATES = [
    ("make_date", [2024, 1, 31]), ("make_date", [2024, 2, 29]), ("make_date", [2023, 2, 29]), ("make_date", [2023, 2, 30]),
    ("make_date", [0, 1, 1]), ("make_date", [10000, 1, 1]), ("make_date", [2024, 13, 1]), ("make_date", [2024, 1, 0]),
    ("make_date", [2024.0, 1, 1]), ("make_date", ["2024", 1, 1]), ("make_date", [1, 1, 1]), ("make_date", [9999, 12, 31]),
    ("make_moment", [2024, 1, 31, 10, 30, 0, 0]), ("make_moment", [2024, 1, 31, 10, 30, 0, 5]), ("make_moment", [2024, 1, 31, 0, 0, 7, 0]),
    ("make_moment", [2024, 1, 1, 24, 0, 0, 0]), ("make_moment", [2024, 1, 1, 0, 60, 0, 0]), ("make_moment", [2024, 1, 1, 0, 0, 60, 0]),
    ("make_moment", [2024, 1, 1, 0, 0, 0, 1000000]), ("make_moment", [2024, 1, 1, -1, 0, 0, 0]),
    ("make_time", [10, 30, 0, 0]), ("make_time", [10, 30, 5, 7]), ("make_time", [0, 0, 0, 0]), ("make_time", [23, 59, 59, 999999]),
    ("delta", [1, 7384, 5, 0, 0, 0, 0]), ("delta", [0, -1, 0, 0, 0, 0, 0]), ("delta", [0, 0, 0, 0, 0, -1, 0]), ("delta", [-2, 0, 0, 0, 0, 3, 0]),
    ("delta", [0, 0, 0, 0, 0, 0, 0]), ("delta", [1, 1, 1, 1, 1, 1, 1]), ("delta", [1.5, 0, 0, 0, 0, 0, 0]), ("delta", [0, 0.0000015, 0, 0, 0, 0, 0]),
    ("delta", [0, 0, 0.5, 0, 0, 0, 0]), ("delta", [0, 0, 1.5, 0, 0, 0, 0]), ("delta", [0, 0, 2.5, 0, 0, 0, 0]), ("delta", [0, 1.1, 0, 0, 0, 0, 0]),
    ("delta", [999999999, 0, 0, 0, 0, 0, 0]), ("delta", [1000000000, 0, 0, 0, 0, 0, 0]), ("delta", [-999999999, 0, 0, 0, 0, 0, 0]),
    ("delta", [0, 0, 0, 0, 0, 0, 2.25]), ("delta", ["1", 0, 0, 0, 0, 0, 0]), ("delta", [0, 0, 0, 0, 90.25, 0, 0]),
    ("shown", [2024, 1, 31]), ("shown", [5, 6, 7]), ("shown", [2000, 2, 29]),
    ("shown_moment", [2024, 1, 31, 10, 30, 0, 0]), ("shown_moment", [2024, 1, 31, 10, 30, 5, 123456]),
    ("formatted", [2024, 1, 31, 13, 5, 9, 123, "%a %A %w %d %b %B %m %y %Y %j %U %W %c %x %X %% %G %V %u"]),
    ("formatted", [2024, 1, 31, 13, 5, 9, 123, "%H %I %p %M %S %f %z %Z %e %D %T %F %R %r %h %C %g %k %l %n %t"]),
    ("formatted", [2024, 12, 30, 0, 0, 0, 0, "%G-W%V-%u %U %W %j"]), ("formatted", [2021, 1, 3, 12, 0, 0, 0, "%G-W%V-%u %U %W %j %I %p"]),
    ("formatted", [2020, 12, 31, 23, 59, 59, 999999, "%G-W%V-%u %U %W %j %l %p"]), ("formatted", [5, 1, 1, 0, 0, 0, 0, "%Y %y %G %C %F %c"]),
    ("formatted", [2024, 1, 1, 0, 0, 0, 0, "%Q %"]), ("formatted", [2024, 1, 1, 0, 0, 0, 0, "100%% done, %%d"]),
    ("formatted_aware", ["%z %Z %:z %c"]), ("formatted_date", [2024, 1, 31, "%H:%M %d/%m"]),
    ("in_fstring", [2024, 1, 31]), ("bad_spec", []),
    ("plus_days", [2024, 1, 31, 1]), ("plus_days", [2024, 2, 28, 1]), ("plus_days", [2023, 2, 28, 1]), ("plus_days", [2024, 12, 31, 1]),
    ("plus_days", [2024, 3, 1, -1]), ("plus_days", [2024, 1, 1, 366]), ("plus_days", [9999, 12, 31, 1]), ("plus_days", [1, 1, 1, -1]),
    ("ordered", [2026, 12, 20, 12]), ("ordered", [2026, 12, 20, 0]), ("ordered", [2024, 3, 1, -1]),
    ("days_between", ["2024-01-01", "2024-12-31"]), ("days_between", ["2024-03-01", "2024-02-01"]), ("days_between", ["1900-01-01", "2100-01-01"]),
    ("arithmetic", []), ("operator_error", [1]), ("operator_error", [2]), ("operator_error", [3]), ("operator_error", [4]),
    ("operator_error", [5]), ("operator_error", [6]), ("operator_error", [7]), ("operator_error", [8]), ("operator_error", [9]),
    ("operator_error", [10]), ("operator_error", [11]),
    ("equality", []), ("zones", []), ("bad_zone", [24]), ("bad_zone", [-25]),
    ("from_iso", ["2024-01-31"]), ("from_iso", ["2024-01-31T10:30"]), ("from_iso", ["2024-01-31 10:30:05"]), ("from_iso", ["2024-01-31T10:30:05.123"]),
    ("from_iso", ["2024-01-31T10:30:05.123456789"]), ("from_iso", ["2024-01-31T10:30:05,5"]), ("from_iso", ["2024-01-31T10:30Z"]),
    ("from_iso", ["2024-01-31T10:30:05+05:30"]), ("from_iso", ["2024-01-31T10:30:05-08:00"]), ("from_iso", ["2024-01-31T10:30+0530"]),
    ("from_iso", ["2024-01-31T10"]), ("from_iso", ["20240131T103005"]), ("from_iso", ["2024-01-31T24:00"]), ("from_iso", ["2024-W05-3T10:30"]),
    ("from_iso", ["bad"]), ("from_iso", ["2024-01-31T25:00"]), ("from_iso", ["2024-1-31"]), ("from_iso", ["2024-01-31T"]),
    ("from_iso_date", ["2024-01-31"]), ("from_iso_date", ["20240131"]), ("from_iso_date", ["2024-W05-3"]), ("from_iso_date", ["2024W053"]),
    ("from_iso_date", ["2024-W05"]), ("from_iso_date", ["2020-W53-7"]), ("from_iso_date", ["2024-1-31"]), ("from_iso_date", ["2024-02-30"]),
    ("from_iso_date", ["2024-01-31T10:30"]), ("from_iso_time", ["10:30"]), ("from_iso_time", ["10:30:05.5+05:30"]), ("from_iso_time", ["25:00"]),
    ("parsed", ["31/01/2024 10:30", "%d/%m/%Y %H:%M"]), ("parsed", ["Jan 5 2024 3:04PM", "%b %d %Y %I:%M%p"]),
    ("parsed", ["wednesday, 31 january 24", "%A, %d %B %y"]), ("parsed", ["2024-01-31T10:30:00+0530", "%Y-%m-%dT%H:%M:%S%z"]),
    ("parsed", ["2024-01-31 10:30:00Z", "%Y-%m-%d %H:%M:%S%z"]), ("parsed", ["2024-01-31 10:30:00-08:00", "%Y-%m-%d %H:%M:%S%z"]),
    ("parsed", ["2024 032", "%Y %j"]), ("parsed", ["12:30:45.5", "%H:%M:%S.%f"]), ("parsed", ["70", "%y"]), ("parsed", ["68", "%y"]),
    ("parsed", ["2024", "%d"]), ("parsed", ["31/01/2024x", "%d/%m/%Y"]), ("parsed", ["31-01-2024", "%d/%m/%Y"]), ("parsed", ["30/02/2024", "%d/%m/%Y"]),
    ("parsed", ["2024  01   31", "%Y %m %d"]), ("parsed", ["12 AM", "%I %p"]), ("parsed", ["12 PM", "%I %p"]), ("parsed", ["Wed Jan 31 10:30:00 2024", "%c"]),
    ("parsed", ["01/31/24", "%x"]), ("parsed", ["1", "%Q"]), ("parsed", ["5%", "%d%%"]),
    ("from_stamp", [0]), ("from_stamp", [1706697000]), ("from_stamp", [1706697000.5]), ("from_stamp", [-86400.25]),
    ("from_ordinal", [1]), ("from_ordinal", [738916]), ("from_ordinal", [0]), ("from_ordinal", [3652059]),
    ("replaced", [2024, 1, 15]), ("replaced", [2024, 1, 31]), ("combined", []), ("by_module", []),
    ("countdown", ["2027-02-02", "2026-12-18"]), ("countdown", ["2027-02-02", "2027-03-01"]),
]

# For collections: Counter and defaultdict.
COLLECTIONS = [
    ("counted", ["abracadabra"]), ("counted", [["b", "a", "b", "c", "a", "b"]]), ("counted", [[]]), ("counted", [{"a": 2, "b": -1}]),
    ("counted", [[3, 1, 3]]), ("common", ["abracadabra", 2]), ("common", ["abracadabra", 0]), ("common", ["abracadabra", -1]),
    ("common", ["abracadabra", 10]), ("all_common", ["mississippi"]), ("all_common", [["x", "y", "y", "x", "z"]]),
    ("reading", ["banana", "a"]), ("reading", ["banana", "z"]), ("literal_key", []),
    ("updated", ["aab", "bc", "a"]), ("updated", ["aab", {"b": 5}, {"a": 3}]), ("updated", ["", "", ""]),
    ("counting_by_hand", [["red", "blue", "red", "green", "red"]]), ("counting_by_hand", [[]]),
    ("arithmetic", ["aab", "bcc"]), ("arithmetic", ["aab", "abbc"]), ("arithmetic", ["", "x"]),
    ("equal", []), ("counter_errors", [1]), ("counter_errors", [2]), ("counter_errors", [3]), ("counter_errors", [4]),
    ("joined", []), ("joined_default", []), *[("joined_errors", [which]) for which in range(1, 8)],
    ("as_json_ready", ["hello"]),
    ("grouped", [["ant", "bee", "asp", "cat", "bat"]]), ("grouped", [[]]), ("tallied", [["a", "b", "a"]]), ("factories", []),
    ("no_factory", ["a"]), ("no_factory", ["z"]), ("missing_reads", ["k"]),
    ("word_report", ["The cat, the hat. The end!"]), ("word_report", [""]),
]

# For itertools and functools.reduce: lists of what CPython's iterators give.
ITERS = [
    ("chained", ["ab", [1, 2]]), ("chained", [[], "xy"]), ("chain_error", []),
    ("running", [[3, 1, 4, 1, 5]]), ("running", [[]]), ("running", [[2.5, 2]]),
    ("runs", ["aabbbcaa"]), ("runs", [[1, 1, 2, 3, 3]]), ("runs", [[]]), ("runs_by", [["a", "b", "cc", "dd", "e"]]),
    ("runs_lambda", [["bee", "ant", "asp", "cat", "cow"]]),
    ("chosen", ["abcd", 2]), ("chosen", ["abc", 0]), ("chosen", ["abc", 3]), ("chosen", ["abc", 4]), ("chosen", ["", 1]),
    ("chosen", [[1, 2, 3], -1]), ("chosen", ["abc", 1.5]), ("chosen_again", ["abc", 2]), ("chosen_again", ["", 2]),
    ("chosen_again", ["ab", 0]), ("arranged", ["abc", 2]), ("arranged", ["abc", 4]), ("arranged", ["ab", -1]), ("arranged_all", [[1, 2, 3]]),
    ("arranged_all", [[]]), ("crossed", ["ab", [1, 2]]), ("crossed", ["ab", []]), ("crossed_repeat", ["ab", 2]), ("crossed_repeat", ["ab", 0]),
    ("crossed_repeat", ["ab", -1]), ("crossed_none", []),
    ("sliced", ["abcdefg", 3]), ("sliced", ["abc", 10]), ("sliced", ["abc", None]), ("sliced", ["abc", -1]), ("sliced", ["abc", 1.5]),
    ("sliced_from", ["abcdefg", 2, None, None]), ("sliced_from", ["abcdefg", None, 4, 2]), ("sliced_from", ["abcdefg", 1, 6, 2]),
    ("sliced_from", ["abc", 0, 3, 0]), ("sliced_from", ["abc", -1, 3, None]),
    ("longest", ["abc", "x"]), ("longest", ["", ""]), ("pairs", ["abcd"]), ("pairs", ["a"]),
    ("batches", ["abcdefg", 3]), ("batches", ["", 2]), ("batches", ["abc", 0]), ("batches", ["abc", 1.5]), ("batches_strict", ["abcd", 2]),
    ("batches_strict", ["abc", 2]), ("picked", ["abcdef", [1, 0, 1, 0, 1]]), ("picked", ["ab", [1, 1, 1, 1]]),
    ("whiles", [[1, 3, 5, 2, 6]]), ("whiles", [[]]), ("repeated", ["x", 3]), ("repeated", ["x", 0]), ("repeated", ["x", -2]),
    ("reduced", [[3, 1, 4, 1, 5]]), ("reduce_empty", []), ("reduce_words", [["ab", "cde", ""]]), ("mapped_helper", [[1, 3, 5, 7]]),
    ("schedule", [["Ada", "Bo", "Cy", "Di"]]),
]

# For statistics, string and math.fsum.
SCORES = [105, 129, 87, 86, 111, 111, 89, 81, 108, 92, 110, 100, 75, 105, 103, 109, 76, 119, 99, 91]
STATS = [
    ("averages", [[1, 2, 3, 4]]), ("averages", [[0.1, 0.2, 0.3]]), ("averages", [[2.5, 3.25, 5.5, 11.25, 11.75]]), ("averages", [SCORES]),
    ("averages", [[7]]), ("averages", [[-1.5, 2, True]]), ("mean_of", [[1e50, 1, -1e50] * 50]), ("mean_of", [[]]), ("mean_of", [["a"]]),
    ("mean_of", [[1, {"float": "inf"}]]), ("mean_of", [[{"float": "inf"}, {"float": "-inf"}]]), ("mean_of", [[{"float": "nan"}, 1]]),
    ("fmean_of", [[3.5, 4.0, 5.25], [1, 2, 3]]), ("fmean_of", [[1, 2], [1]]), ("fmean_of", [[1, 2], [1, -1]]), ("fmean_of", [[], None]),
    ("spread", [[2.75, 1.75, 1.25, 0.25, 0.5, 1.25, 3.5]]), ("spread", [[1.5, 2.5, 2.5, 2.75, 3.25, 4.75]]), ("spread", [SCORES]),
    ("spread", [[1, 2, 3, 4]]), ("spread", [[0.1] * 7 + [0.3]]), ("spread", [[5, 5, 5]]),
    ("spread_about", [[1, 2, 3, 4], 2.5]), ("spread_about", [[1.5, 2.5, 2.5], 2]),
    ("sample_spread", [[1]]), ("sample_spread", [[1, {"float": "inf"}]]), ("population_spread", [[]]), ("population_spread", [[3]]),
    ("other_means", [[54, 24, 36]]), ("other_means", [[2.5, 3, 10]]), ("other_means", [[40, 60]]),
    ("harmonic_weighted", [[40, 60], [5, 30]]), ("harmonic_weighted", [[40, 60], [5]]), ("harmonic_weighted", [[40, 60], [-1, 2]]),
    ("geometric", [[1, 0, 4]]), ("geometric", [[1, -2]]), ("geometric", [[]]), ("harmonic", [[1, 0, 4]]), ("harmonic", [[-1, 2]]),
    ("harmonic", [[]]), ("harmonic", [[3]]), ("harmonic", [["a"]]),
    ("grouped", [[52, 52, 53, 54], 1]), ("grouped", [[1, 2, 2, 3, 4, 4, 4, 4, 4, 5], 1]), ("grouped", [[1, 3, 3, 5, 7], 2]),
    ("grouped", [[], 1]), ("grouped", [[1, 2], "x"]),
    ("modes", [["red", "blue", "blue", "red", "green", "red"]]), ("modes", ["aabbbbccddddeeffffgg"]), ("modes", [[1, 1, 2, 2]]),
    ("mode_of", [[]]), ("mode_of", [[[1]]]),
    ("cuts", [SCORES, 4, "exclusive"]), ("cuts", [SCORES, 10, "inclusive"]), ("cuts", [[1, 2], 4, "exclusive"]), ("cuts", [[7], 3, "exclusive"]),
    ("cuts", [[], 4, "exclusive"]), ("cuts", [[1, 2, 3], 0, "exclusive"]), ("cuts", [[1, 2, 3], 4, "nearest"]),
    ("relations", [[1, 2, 3, 4, 5, 6, 7, 8, 9], [1, 2, 3, 1, 2, 3, 1, 2, 3]]), ("relations", [[1971, 1975, 1979, 1982, 1983], [1, 2, 3, 4, 5]]),
    ("relations", [[0.5, 1.5, 2.5, 3.5], [2.1, 3.9, 6.2, 7.8]]), ("correlate", [[1, 2, 3], [1, 1, 1], "linear"]),
    ("correlate", [[1, 2, 3], [1, 2], "linear"]), ("correlate", [[1], [1], "linear"]), ("correlate", [[1, 2], [3, 4], "spearman"]),
    ("correlate", [[1, 2, 2, 3, 5], [5, 4, 4, 1, 2], "ranked"]), ("regress", [[1, 1, 1], [1, 2, 3]]),
    ("caught", [[]]), ("caught", [[1, 2]]), ("caught_by_module", [[1]]), ("caught_as_value_error", [[]]),
    ("exact_sum", [[0.1] * 10]), ("exact_sum", [[1e100, 1.0, -1e100, 1e-100, 1e50, -1.0, -1e50]]), ("exact_sum", [[]]),
    ("exact_sum", [[{"float": "inf"}, 1]]), ("exact_sum", [[{"float": "inf"}, {"float": "-inf"}]]), ("exact_sum", [[{"float": "nan"}, {"float": "inf"}]]),
    ("letters", []), ("capitalised", ["hello wORLD  of   python", None]), ("capitalised", ["a-b-c d", "-"]), ("capitalised", ["", None]),
    ("strong_password", ["Hunter2!"]), ("strong_password", ["password"]), ("report", [SCORES]),
]

# For re: each translation rule, and CPython's parser errors at their positions.
PATTERNS = [
    ("searched", [r"(?P<word>\w+) (\d+)?", "hi there 42", 0]), ("searched", [r"\d+", "no digits", 0]), ("searched", [r"b+", "aabbbcc", 0]),
    ("searched", [r"^b", "a\nb", 0]), ("searched", [r"^b", "a\nb", 8]), ("searched", [r"a$", "a\n", 0]), ("searched", [r"a$", "a\nb", 0]),
    ("searched", [r"a$", "a\nb", 8]), ("searched", [r"\Aa", "ba", 0]), ("searched", [r"a\Z", "a\n", 0]), ("searched", [".", "\r", 0]),
    ("searched", [".", "\n", 0]), ("searched", [".", "\n", 16]), ("searched", [r"\d+", "x١٢3", 0]), ("searched", [r"\d+", "x١٢3", 256]),
    ("searched", [r"\w+", "café", 0]), ("searched", [r"\w+", "café", 256]), ("searched", [r"\bé", "é", 0]), ("searched", [r"\bb", "ab b", 0]),
    ("searched", [r"\Bb", "ab b", 0]), ("searched", [r"\s+", "a\x1c\x85b", 0]), ("searched", [r"\s", "a\ufeffb", 0]),
    ("searched", [r"HELLO", "say hello", 2]), ("searched", [r"(?i)hello", "say HeLLo", 0]), ("searched", [r"(?i)straße", "STRASSE straße", 0]),
    ("searched", [r"a b # comment", "ab", 64]), ("searched", [r"(?x) a \  b", "a b", 0]), ("searched", [r"[ ]", "a b", 64]),
    ("searched", [r"(?s:.)", "\n", 0]), ("searched", [r"(?m:^b)", "a\nb", 0]), ("searched", [r"(?a)\w+", "éa", 0]),
    ("searched", [r"a{2,3}", "aaaa", 0]), ("searched", [r"a{,2}b", "aaab", 0]), ("searched", [r"a{,}", "aa", 0]), ("searched", [r"a{}", "a{}", 0]),
    ("searched", [r"{}x", "{}x", 0]), ("searched", [r"a{3", "a{3", 0]), ("searched", [r"x(?#c)*", "xxx", 0]), ("searched", [r"a*?b", "aab", 0]),
    ("searched", [r"a+?", "aaa", 0]), ("searched", [r"(a)|(b)", "b", 0]), ("searched", [r"(a)(b)?", "ac", 0]), ("searched", [r"(?:ab)+", "ababc", 0]),
    ("searched", [r"(?P<x>a)(?P=x)", "aa", 0]), ("searched", [r"(a)\1", "aa", 0]), ("searched", [r"(a)\10", "a\x08", 0]), ("searched", [r"\08", "\x008", 0]),
    ("searched", [r"\101", "A", 0]), ("searched", [r"\x41\u0042\U00000043", "ABC", 0]), ("searched", [r"[\x41-\x43]+", "ABCD", 0]),
    ("searched", [r"(?<=a)b", "ab", 0]), ("searched", [r"(?<!a)b", "ab cb", 0]), ("searched", [r"a(?=b)", "ac ab", 0]), ("searched", [r"a(?!b)", "ab ac", 0]),
    ("searched", [r"(?=a)*b", "b", 0]), ("searched", [r"[]a]+", "a]b", 0]), ("searched", [r"[^]a]+", "a]bc", 0]), ("searched", [r"[a-]+", "a-b", 0]),
    ("searched", [r"[\d.]+", "v1.2.3", 0]), ("searched", [r"[^\d]+", "12ab3", 0]), ("searched", [r"[\W]+", "ab, c", 0]), ("searched", [r"[^\W]+", "-ab-", 0]),
    ("searched", [r"[\w\s]+", "a b!", 0]), ("searched", [r"[^\Wb]+", "-abc-", 0]), ("searched", [r"[\b]", "a\x08", 0]), ("searched", [r"😀+", "a😀😀b", 0]),
    ("searched", [r"b", "😀😀b", 0]), ("searched", [r"[😀-😂]", "x😁", 0]), ("searched", [r"\.", "a.b", 0]), ("searched", [r"a|", "b", 0]),
    ("matched", [r"a", "ba"]), ("matched", [r"b", "ba"]), ("matched", [r"\w+", "hi there"]), ("whole", [r"a|ab", "ab"]), ("whole", [r"a", "ab"]),
    ("whole", [r"\d{3}-\d{4}", "555-1234"]), ("whole", [r"a$", "a\n"]),
    ("found", [r"\d+", "a1b22c333", 0]), ("found", [r"(a)(b)?", "ab a", 0]), ("found", [r"(\d+)", "a1b22", 0]), ("found", [r"x*", "abxd", 0]),
    ("found", [r"\b", "a b", 0]), ("found", [r"(?i)A", "aAa", 0]), ("found", [r"a", "AaA", 2]), ("found", [r"^\w", "ab\ncd", 8]), ("found", [r"", "ab", 0]),
    ("found", [r"(a)|b", "ab", 0]), ("found", [r"😀|x", "😀x😀", 0]),
    ("every", [r"\w+", "hi there"]), ("every", [r"x*", "axb"]), ("every", [r"(?P<n>\d)", "a1b2"]), ("every", [r"b", "😀b😀b"]),
    ("replaced", [r"x*", "-", "abxd", 0]), ("replaced", [r"(\w)(\d)", r"\2\1\g<0>\\n\&", "a1 b2", 0]), ("replaced", [r"a", "b", "aaa", 2]),
    ("replaced", [r"(?P<n>\d)", r"<\g<n>>", "a1b2", 0]), ("replaced", [r"(a)|b", r"[\1]", "ab", 0]), ("replaced", [r"\s+", " ", "a  b\n\tc", 0]),
    ("replaced", [r"", "-", "abc", 0]), ("replaced", [r"a", r"\n\t\\", "a", 0]), ("replaced", [r"(a)", r"\g<1>0", "a", 0]), ("replaced", [r"o", "0", "😀o😀o", 1]),
    ("replaced_n", [r"a", "b", "aaa"]), ("replaced_n", [r"z", "b", "aaa"]), ("replaced_by", [r"\w+", "hi there"]), ("replaced_by_helper", [r"\d", "a1b2"]),
    ("split_up", [r"x*", "axbc", 0]), ("split_up", [r"\b", "a b", 0]), ("split_up", [r"(-)", "a-b-c", 1]), ("split_up", [r",\s*", "a, b,c", 0]),
    ("split_up", [r"(,)|(;)", "a,b;c", 0]), ("split_up", [r"\d", "abc", 0]), ("split_up", [r"", "abc", 0]), ("split_up", [r"b", "😀b😀", 0]),
    ("escaped", ["a.b*c d-e\t#&~"]), ("escaped", ["héllo_1"]), ("escaped", ["()[]{}?*+|^$\\"]),
    ("compiled", [r"(a)(?P<b>b)", 0]), ("compiled", [r"a+", 2 | 8]), ("compiled", [r"x", 256]), ("compiled", [r"(?i)(?m)a", 0]), ("compiled", [r"a", 64]),
    ("with_pattern", ["  hello world "]), ("from_pos", ["one two three", 4, None]), ("from_pos", ["one two three", 4, 6]), ("from_pos", ["one two", 20, None]),
    ("match_parts", [r"(\w+)@(\w+)?", "bob@ x"]), ("match_parts", [r"(?P<u>\w+)@(?P<h>\w+)", "bob@host"]),
    ("group_error", [5]), ("group_error", ["b"]), ("group_error", ["a"]),
    ("bad", ["(a"]), ("bad", ["a)"]), ("bad", ["*a"]), ("bad", ["a**"]), ("bad", ["[a"]), ("bad", [r"\q"]), ("bad", ["[z-a]"]), ("bad", ["(?<x"]),
    ("bad", ["(?P<1x>a)"]), ("bad", ["(?P<a>x)(?P<a>y)"]), ("bad", [r"\5"]), ("bad", ["(?P=nope)"]), ("bad", ["a(?i)"]), ("bad", ["a{2,1}"]),
    ("bad", ["(?(1)a|b)"]), ("bad", [r"[\q]"]), ("bad", ["(?P<>a)"]), ("bad", ["a|*"]), ("bad", ["\\"]), ("bad", ["[]"]), ("bad", ["[^]"]),
    ("bad", ["(?"]), ("bad", ["(?Px)"]), ("bad", ["{,}"]), ("bad", ["x{2}{3}"]), ("bad", [r"(a)\2"]), ("bad", ["(?P<a>(?P=a))"]),
    ("bad", [r"\777"]), ("bad", [r"[\d-z]"]), ("bad", [r"[a-\d]"]), ("bad", ["(?i)a(?m)b"]), ("bad", [r"\x4"]), ("bad", ["(?au)a"]),
    ("bad", ["(?i)(?m)a"]), ("bad", ["(?x: a b )"]), ("bad", ["(?-s:.)"]), ("bad", ["(?#unclosed"]), ("bad", ["a{3"]), ("bad", ["(?P<a)"]),
    ("bad_template", ["a", r"\q"]), ("bad_template", ["a", r"\3"]), ("bad_template", ["(a)", r"\g<2>"]), ("bad_template", ["(a)", r"\g<1x>"]),
    ("bad_template", ["(a)", r"\g<x>"]), ("bad_template", ["a", "\\"]), ("bad_template", ["z", r"\q"]),
    ("flag_values", []), ("flag_errors", [1]), ("flag_errors", [2]), ("flag_errors", [3]), ("flag_errors", [4]),
    ("slugify", ["Hello, World! It's 2024"]), ("slugify", [""]), ("is_email", ["ada@example.com"]), ("is_email", ["ada@example"]), ("is_email", ["a b@c.d"]),
]

# For time, uuid and zoneinfo. Offsets in 2024, whose rules every browser has.
CLOCKS = [
    ("clocks", []), ("named", ["dns", "python.org"]), ("named", ["url", "https://spidder.in/"]), ("named", ["oid", "1.2.3"]),
    ("parsed", ["{12345678-1234-5678-1234-567812345678}"]), ("parsed", ["urn:uuid:886313e1-3b8a-5372-9b90-0c9aee199e5d"]),
    ("parsed", ["886313E13B8A53729B900C9AEE199E5D"]), ("parsed", ["886313e1-3b8a"]), ("parsed", ["zz6313e13b8a53729b900c9aee199e5d"]),
    ("parsed", [12]), ("fresh", []),
    ("ordered", ["886313e1-3b8a-5372-9b90-0c9aee199e5d", "6ba7b810-9dad-11d1-80b4-00c04fd430c8"]),
    ("ordered", ["6ba7b810-9dad-11d1-80b4-00c04fd430c8", "6ba7b8109dad11d180b400c04fd430c8"]),
    ("zoned", ["America/New_York", 2024, 1, 15, 9, 30]), ("zoned", ["America/New_York", 2024, 7, 15, 9, 30]),
    ("zoned", ["Europe/Paris", 2024, 7, 1, 12, 0]), ("zoned", ["Asia/Kolkata", 2024, 3, 1, 8, 15]),
    ("zoned", ["Asia/Kathmandu", 2024, 3, 1, 8, 15]), ("zoned", ["Australia/Sydney", 2024, 1, 1, 0, 0]),
    ("zoned", ["America/Sao_Paulo", 2024, 6, 1, 18, 0]), ("zoned", ["Asia/Dubai", 2024, 6, 1, 18, 0]),
    ("zoned", ["Europe/London", 2024, 7, 1, 12, 0]), ("zoned", ["Asia/Tokyo", 2024, 7, 1, 12, 0]), ("zoned", ["UTC", 2024, 7, 1, 12, 0]),
    ("zoned", ["Etc/GMT+5", 2024, 7, 1, 12, 0]), ("zoned", ["Asia/Kolkata", 1850, 1, 1, 0, 0]), ("zoned", ["Asia/Kolkata", 1943, 1, 1, 0, 0]),
    ("folded", ["America/New_York", 2024, 3, 10, 2, 30]), ("folded", ["America/New_York", 2024, 11, 3, 1, 30]),
    ("folded", ["Europe/Paris", 2024, 10, 27, 2, 30]), ("folded", ["Australia/Sydney", 2024, 4, 7, 2, 30]),
    ("folded", ["Europe/Paris", 2024, 6, 1, 12, 0]),
    ("from_utc", ["America/New_York", 2024, 11, 3, 5, 30]), ("from_utc", ["America/New_York", 2024, 11, 3, 6, 30]),
    ("from_utc", ["Asia/Kolkata", 2024, 12, 31, 20, 0]), ("from_utc", ["America/Los_Angeles", 2024, 3, 10, 10, 0]),
    ("converted", ["Europe/Paris", "Asia/Tokyo", 2024, 7, 1, 9]), ("converted", ["America/New_York", "Europe/London", 2024, 3, 20, 23]),
    ("across", ["America/New_York"]), ("across", ["Europe/Paris"]), ("zone_values", ["America/New_York"]), ("zone_values", ["UTC"]), ("zone_values", ["Etc/GMT-14"]),
    ("found", ["Foo/Bar"]), ("found", ["america/new_york"]), ("found", ["Asia/Kolkata"]), ("found_as_key_error", ["Nowhere/City"]),
    ("zone", ["../etc"]), ("zone", ["/etc/zone"]), ("zone", ["Europe/Paris/"]), ("zone", [""]), ("zone", [5]),
]

# For collections.deque, collections.namedtuple, typing.NamedTuple and functools.partial.
QUEUES = [
    ("reachable", [{"a": ["b", "c"], "b": ["d"], "c": ["d", "e"], "e": ["a"]}, "a"]), ("reachable", [{}, "x"]),
    ("window_sums", [[1, 2, 3, 4, 5, 6], 3]), ("window_sums", [[1, 2], 3]),
    ("turned", [[1, 2, 3, 4], 2]), ("turned", [[1, 2, 3, 4], -1]), ("turned", [[], 5]),
    ("bounded", [[1, 2, 3], 3]), ("bounded", [[1, 2, 3], 0]), ("bounded", [[], 2]),
    ("changed", [["a", "b", "c"]]), ("changed", [[1]]), ("emptied", [[1, 2]]),
    ("made", [[1, 2], -1]), ("made", [[1, 2], "2"]), ("made", [[1, 2, 3, 4], 2]),
    ("cards", ["A", "spades"]), ("cards", ["10", "hearts"]),
    ("points", [3, -4]), ("points", [0, 0]), ("made_from", [[1, 2]]), ("made_from", [[1]]), ("made_from", [[1, 2, 3]]),
    ("partials", [[1, 2, 3]]), ("partials", [[9, 4, 1, 6]]),
]

# For statistics.NormalDist.
NORMAL = [
    ("normal", [100, 15, 120]), ("normal", [0, 1, 0.5]), ("normal", [2.5, 0.5, 2.0]), ("normal", [-3, 4, 10]),
    ("normal_tails", [0.5]), ("normal_tails", [2]), ("normal_tails", [5]), ("normal_tails", [8.5]),
    ("normal_maths", [100, 15]), ("normal_maths", [0.5, 2.5]),
    ("normal_fit", [[2.5, 3.25, 5.5, 11.25, 11.75]]), ("normal_fit", [[1, 2]]), ("normal_fit", [[1]]),
    ("normal_draws", [42]), ("normal_draws", [7]),
    ("normal_errors", [1, 0]), ("normal_errors", [1, 1.5]), ("normal_errors", [-1, 0.5]), ("normal_errors", [0, 0.5]),
]

MODULES = {
    "maths": MATH, "randoms": RANDOM, "jsons": JSON, "dates": DATES, "counters": COLLECTIONS, "iters": ITERS,
    "stats": STATS + NORMAL, "patterns": PATTERNS, "clocks": CLOCKS, "queues": QUEUES,
}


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
    modules = {}
    for module, cases in MODULES.items():
        spec = importlib.util.spec_from_file_location(module, PARTS / f"{module}.py")
        helpers = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(helpers)
        out = []
        for name, args in cases:
            case = {"call": name, "args": args}
            try:
                case["ok"] = encode(getattr(helpers, name)(*decode(json.loads(json.dumps(args)))))
            except Exception as error:  # noqa: BLE001 - the exception is the answer
                case["error"] = type(error).__name__
                case["message"] = str(error)
            out.append(case)
        modules[module] = out
    return {"python": sys.version.split()[0], "modules": modules}


def main():
    text = json.dumps(answers(), indent=1) + "\n"
    if "--check" in sys.argv:
        current = OUT.read_text() if OUT.exists() else ""
        # The CPython version may differ; the answers may not.
        strip = lambda data: {**json.loads(data), "python": None}  # noqa: E731
        if not current or strip(current) != strip(text):
            sys.exit(f"{OUT.relative_to(ROOT)} is out of date: run python3 tools/stdlib-oracle.py")
        return
    OUT.write_text(text)
    print(f"wrote {sum(map(len, MODULES.values()))} answers to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
