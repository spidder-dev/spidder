#!/usr/bin/env python3
"""Write the answers spidder's compiled helpers must give, from CPython.

Runs every case below on tests/fixtures/parts/logic.py in CPython, and
writes what each returned, or the name of the exception it raised.
tests/helpers.mjs then runs the same calls on what spidder compiled.

    python3 tools/helpers-oracle.py          # rewrite the answers
    python3 tools/helpers-oracle.py --check  # fail if they are out of date
"""

import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "tests" / "fixtures" / "parts" / "logic.py"
OUT = ROOT / "tests" / "fixtures" / "data" / "helpers-oracle.json"

# (function, arguments). Keep the values JSON: lists, dicts with string keys,
# strings, numbers, booleans and None.
CASES = [
    ("grade", [95]), ("grade", [80]), ("grade", [50]), ("grade", [10]),
    ("describe", [[]]), ("describe", [{}]), ("describe", [""]), ("describe", [[1]]), ("describe", [[2]]), ("describe", [0]),
    ("sign", [3]), ("sign", [-2]), ("sign", [0]),
    ("nothing", [True]), ("nothing", [False]), ("falls_off", [2]),
    ("summary", [[{"status": "paid", "amount": "10.5"}, {"status": "cancelled", "amount": "3"},
                  {"status": "paid", "amount": "oops"}, {"status": "new", "amount": "2"}]]),
    ("summary", [[]]),
    ("stats", [[3, -1, 7, 2]]), ("stats", [[-1]]), ("stats", [[]]), ("stats", [[1, "a"]]),
    ("letters", ["a b c"]), ("keys_of", [{"x": 1, "y": 2}]), ("keys_of", ["hi"]),
    ("pairs", [["p", "q", "r"]]),
    ("first_over", [[1, 5, 9], 4]), ("first_over", [[1, 2], 4]),
    ("collatz", [6]), ("collatz", [1]), ("grid", [3, 3]), ("countdown", [3]), ("countdown", [0]),
    ("last_seen", [[1, 2]]), ("last_seen", [[]]),
    ("operators", [5]), ("operators", [2.5]),
    ("build_text", [["a", "b", "c"]]), ("build_text", [[]]),
    ("fib", [8]), ("fib", [0]),
    ("unpack", [[1, 2]]), ("unpack", ["xy"]), ("unpack", [[1, 2, 3]]), ("unpack", [[1]]), ("unpack", [5]),
    ("join_lists", [[1], [2, 3]]), ("join_lists", ["a", "b"]), ("join_lists", [[1], "b"]), ("join_lists", ["a", 1]),
    ("join_lists", [1, "a"]), ("join_lists", [None, 1]), ("join_lists", [True, 2]),
    ("add_any", [[1], [2]]), ("add_any", [1.5, 2]), ("add_any", ["x", "y"]),
    ("list_changes", [3]), ("list_changes", [0]),
    ("removes_dict", [[{"id": 1}, {"id": 2}, {"id": 3}]]), ("removes_dict", [[{"id": 1}]]),
    ("remove_missing", [2]), ("remove_missing", [5]), ("pop_empty", []),
    ("set_out_of_range", [-3]), ("set_out_of_range", [3]), ("set_out_of_range", ["1"]),
    ("emptied", []),
    ("word_counts", ["the cat the hat THE"]), ("word_counts", [""]),
    ("dict_changes", []), ("bump_missing", []), ("pop_missing", ["a"]), ("pop_missing", ["b"]),
    ("sorted_copy", [[3, 1, 2]]),
    ("parse_age", ["42"]), ("parse_age", ["x"]), ("parse_age", ["-3"]),
    ("safe_get", [[1, 2], 1]), ("safe_get", [[1, 2], 5]), ("safe_get", [[1, 2], "a"]),
    ("lookup", [{"a": 1}, "a"]), ("lookup", [{"a": 1}, "b"]), ("lookup", [[1], 4]),
    ("divide", [6, 3]), ("divide", [1, 0]),
    ("catch_all", [2]), ("catch_all", [0]), ("catch_all", ["a"]),
    ("reraise", [5]), ("reraise", [0]),
    ("uncaught", ["7"]), ("uncaught", ["x"]),
    ("finally_runs", [False]), ("finally_runs", [True]), ("finally_in_loop", [5]),
    ("raise_plain", []), ("raise_number", []), ("raise_caught_as_parent", []),
    ("labels", [[1, 2.5, "x", None, True]]), ("shouted", [["a", "Bc"]]), ("lengths", [["ab", "", "xyz"]]),
    ("squares", [[1, 2, 3]]), ("graded", [[95, 40]]), ("evens", [[1, 2, 3, 4, 6]]),
    ("present", [[0, 1, "", "a", None, [], [0], {}, False]]), ("labels", [[]]), ("evens", ["abc"]),
    ("total_of_ints", [[1, True, 2.5, "3", 4, False, None]]),
    ("kinds", [["a", 1, 1.5, True, None, [1], {"k": 1}]]),
    ("tuple_basics", []), ("tuple_is_not_list", [[1, 2]]),
    ("tuple_order", [[1, 2], [1, 3]]), ("tuple_order", [[2], [1, 9]]), ("tuple_order", [[1, 2], [1, 2]]),
    ("tuple_against_list", [[1]]), ("join_tuple", [[1], [2]]), ("join_tuple", [[1], 2]),
    ("from_builtins", ["xy"]), ("swapped", [[[1, "a"], [2, "b"]]]),
    ("bounds", [[3, 1, 2]]), ("spread", [[3, 1, 9]]), ("nested", []), ("tuple_kinds", [[3, 1, 2]]),
    ("order", [[10], [9]]), ("order", [[1, 2], [1, 2, 0]]), ("order", ["b", "ab"]), ("order", [None, 1]), ("order", [[1], "a"]),
    ("set_basics", [[3, 1, 2, 3]]), ("set_basics", [[]]),
    ("set_ops", [[1, 2, 3], [2, 3, 4]]), ("set_ops", [[1, 2], [1, 2, 3]]), ("set_ops", [[1], [1]]),
    ("tag_set", [[{"tag": "b"}, {"tag": "a"}, {"tag": ""}, {"tag": "b"}]]),
    ("seen_twice", [["a", "b", "a", "c", "b", "a"]]), ("set_changes", []),
    ("remove_from_set", [1]), ("remove_from_set", [7]), ("hash_rules", []), ("unhashable", []),
    ("unhashable_lookup", [[1]]), ("unhashable_lookup", [2]), ("set_of_pairs", [[[1, "a"], [1, "a"], [0, "b"]]]),
    ("set_against_list", [[1]]), ("bits", [6, 3]), ("bits", [1099511627776, 5]), ("bits", [1.5, 1]),
    ("any_left", [[1], [2], True]), ("any_left", [[1], [1], True]), ("any_left", [[], [], True]), ("any_left", [1, 2, False]),
    ("any_left", [3, 2, False]), ("any_left", [0, 0, False]),
    ("joined", [{"a": 1, "b": 2}, {"b": 3, "c": 4}]), ("joined", [{"a": 1}, {}]), ("joined", [{}, {"a": 1}]), ("joined", [{}, {}]),
    ("joined", [{"a": 1}, [["b", 2]]]), ("joined", [{"a": 1}, None]), ("joined", [None, {"a": 1}]), ("joined", [{"a": 1}, 1]),
    ("joined", [{"a": 1}, "b"]), ("joined_keys", []), ("joined_changed", [{"a": 2, "b": 3}]), ("joined_changed", [{}]),
    ("not_joined", [{"a": 1}, {"a": 1}]),
    ("record_basics", []), ("own_defaults", []),
    ("from_rows", [[{"name": "a", "price": 1.5}, {"name": "b", "price": 2, "qty": 3}]]),
    ("from_rows", [[{"name": "a"}]]), ("from_rows", [[{"name": "a", "price": 1, "colour": "red"}]]),
    ("cart_total", [[{"name": "a", "price": 1.5, "qty": 2}, {"name": "b", "price": 4}]]),
    ("cheapest_first", [[{"name": "a", "price": 3}, {"name": "b", "price": 1}, {"name": "c", "price": 2}]]),
    ("nested_asdict", []), ("missing_field", []), ("field_of_a_dict", [{"name": "x"}]),
    ("replace_unknown", []), ("record_in_set", []), ("records_differ_by_class", []),
    ("maybe", [True]), ("maybe", [False]),
    ("previous", [[1, 2, 3]]), ("shadow", []), ("unbound_constant", []),
    ("in_comprehension", [[1, 10, 2]]), ("recurse", [5]), ("uses_helper", [[99, 60, 3]]),
    ("generated", [[1, 2, 3, 4]]), ("generated", [[]]), ("generated", [[-1, 7]]),
    ("counted", [["a", "b", "a"]]), ("products", [[1, 2, 3]]),
    ("flattened", [[[1, 2], [4], [6, 8, 9], []]]), ("numbered", [[[1, 2], [3, 4]]]), ("numbered", [[[1, 2], [3]]]),
    ("numbered", [[[1, 2, 3]]]), ("numbered", [[5]]),
    ("starred", [[1, 2, 3, 4]]), ("starred", [[1, 2]]), ("starred", [[1]]), ("starred", [[]]), ("starred", [7]),
    ("starred_nested", [[[1, 2, 3], 4]]), ("starred_nested", [[[], 4]]), ("starred_nested", [[1, 2, 3]]),
    ("starred_text", ["abc"]), ("starred_text", ["a"]),
    ("spreads", [[1, 2], [3]]), ("spreads", [["x"], ["y", "x"]]),
    ("walrus", [[1, 2, 3]]), ("walrus", [[5]]), ("walrus", [[]]),
    ("list_methods", [["a", "ccc", "bb", "a"]]), ("list_methods", [[]]), ("dict_methods", []), ("popitem_empty", []), ("pop_returned", []),
    ("text_methods", ["Re: hello there\nsee: you"]), ("text_methods", [""]),
    ("text_index", ["hello", "l"]), ("text_index", ["hello", "z"]),
    ("formatting", ["Ann", 1234.5]), ("formatting", ["it's", 7]),
    ("keyword_calls", [["pear", "fig", "banana"]]), ("keyword_calls", [[]]), ("empty_max", []),
    ("dict_builtin", [[["a", 1], ["b", 2]]]), ("dict_builtin", [[["a", 1, 2]]]), ("dict_builtin", [5]),
    # Loop else, assert, match, *args, generators, nested functions, global,
    # with suppress, try with else, and grouping.
    ("find_index", [["a", "b"], "b"]), ("find_index", [["a"], "z"]), ("find_index", [[], "z"]),
    ("smallest_factor", [91]), ("smallest_factor", [13]), ("smallest_factor", [1]),
    ("rows_until_negative", [[[1, 2], [3, -1, 4], [], [5]]]),
    ("checked", [2, "no"]), ("checked", [0, "must be positive"]), ("checked", [5, ""]),
    ("shape", [None]), ("shape", [True]), ("shape", [0]), ("shape", [1]), ("shape", [-4]), ("shape", [7]),
    ("shape", [2.5]), ("shape", [""]), ("shape", ["hi"]), ("shape", [[]]), ("shape", [["x"]]),
    ("shape", [["cmd", "a", "b"]]), ("shape", [["cmd"]]), ("shape", [[1, 2]]), ("shape", [[1, 2, 3, 4]]),
    ("shape", [{"type": "point", "x": 1, "y": 2}]), ("shape", [{"type": "point", "x": 1}]),
    ("shape", [{"type": "box", "w": 1, "h": 2}]), ("shape", [{}]), ("shape", [{"a": 1}]),
    ("pair_or_not", [[1, 2]]), ("pair_or_not", [[1, 2, 3]]), ("pair_or_not", [[]]), ("pairs_and_strings", []),
    ("item_kinds", []),
    ("positional_only", []), ("gathered", [[7, 8], {"c": 3}]), ("gathered", [[], {}]),
    ("generator_use", [[1, 2, 3]]), ("generator_use", [[]]), ("iter_kinds", ["ab", {"k": 1}]), ("generator_values", []), ("resume_after_break", [[1, 2, 3, 4]]), ("resume_after_break", [[1]]), ("short_circuits", []), ("generator_builtins", []), ("generator_len", []), ("next_of_empty", []), ("next_of_list", [[1]]),
    ("ticks", []), ("counter_demo", [3]), ("counter_demo", [0]),
    ("quiet_ints", [["1", "x", "3"]]), ("quiet_lookup", [[1, 2], 1]), ("quiet_lookup", [[1, 2], 5]),
    ("quiet_lookup", [{"a": 1}, "a"]), ("quiet_lookup", [{"a": 1}, "b"]), ("quiet_lookup", [[1], "a"]),
    ("try_else", ["4"]), ("try_else", ["x"]),
    ("else_raises", ["0"]), ("else_raises", ["x"]), ("else_raises", ["5"]),
    ("group_words", [["apple", "avocado", "bean", "beet", "fig"]]), ("group_words", [[]]),
    # Classes: methods, properties, static and class methods, inheritance,
    # dunders, dataclass methods, Enum, TypedDict, error classes and `with`.
    ("stack_ops", []), ("stack_static", []), ("shapes", []), ("versions", []), ("points", []),
    ("bags", [[1, 2]]), ("colors", ["red"]), ("colors", ["blue"]), ("bad_color", []), ("movie", []),
    ("finder", ["x"]), ("finder", ["y"]), ("uncaught_custom", []),
    ("error_repr", ["key"]), ("error_repr", ["int"]), ("error_repr", ["raised"]), ("error_repr", ["raised_key"]),
    ("error_repr", ["bare"]), ("error_repr", ["own"]), ("error_repr", ["quote"]), ("error_repr_changed", []),
    ("error_repr_nested", []), ("timed", ["none"]), ("timed", ["key"]),
    ("timed_value", []), ("iterate_counter", []), ("attrs", []), ("no_attr", []), ("quiet", [0]), ("quiet", [2]),
    ("sorted_stack", [[3, 1, 2]]), ("sorted_stack", [[3, 1, 2, 0]]),
    # Dict keys that are not strs: ints, floats, bools, None and tuples.
    ("keys_int_keys", []), ("keys_same_key", []), ("keys_none_and_floats", []), ("keys_tuple_keys", []),
    ("keys_order_kept", []), ("keys_methods", []), ("keys_comprehension", [[1, 2, 3]]), ("keys_comprehension", [[]]),
    ("keys_counting", [[3, 1, 3, 4, 6]]), ("keys_equality", []), ("keys_unpack", []), ("keys_build", [[[1, "a"], [2, "b"]]]),
    ("keys_build", [[[1, "a"], [1, "b"]]]), ("keys_bad_key", []), ("keys_missing_int", []), ("keys_as_str", []), ("keys_iterate", []),
    ("keys_match", [0]), ("keys_match", [1]), ("keys_match", [2]),
    ("field", [{"name": "a", "price": 2}, "name"]), ("field", [{"name": "a"}, "price"]), ("field", [{}, "name"]),
    ("field", [{"name": None}, "name"]), ("field", [{"constructor": 1}, "name"]), ("field", [[1], "name"]),
    ("ends", [[1, 2, 3]]), ("ends", [[]]), ("ends", ["ab"]), ("ends", [""]), ("ends", [[None]]),
    ("colour", [0]), ("colour", [1]), ("colour", [2]),
    ("shown_floats", [8]), ("shown_floats", [3]), ("shown_floats", [0]),
    ("held_functions", [[{"a": 1.5, "b": "x"}, {"a": 2, "b": None}]]), ("held_functions", [[]]),
    ("shown_as", ["money"]), ("shown_as", ["plain"]), ("shown_as", ["share"]), ("shown_as", ["missing"]),
]


def answers():
    spec = importlib.util.spec_from_file_location("logic", SOURCE)
    logic = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(logic)
    out = []
    for name, args in CASES:
        case = {"call": name, "args": args}
        try:
            case["ok"] = getattr(logic, name)(*json.loads(json.dumps(args)))
        except Exception as error:  # noqa: BLE001 - the name is the answer
            case["error"] = type(error).__name__
        out.append(case)
    return {"python": sys.version.split()[0], "cases": out}


def main():
    text = json.dumps(answers(), indent=1) + "\n"
    if "--check" in sys.argv:
        current = OUT.read_text() if OUT.exists() else ""
        # The CPython version may differ; the answers may not.
        strip = lambda data: {**json.loads(data), "python": None}  # noqa: E731
        if not current or strip(current) != strip(text):
            sys.exit(f"{OUT.relative_to(ROOT)} is out of date: run python3 tools/helpers-oracle.py")
        return
    OUT.write_text(text)
    print(f"wrote {len(CASES)} answers to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
