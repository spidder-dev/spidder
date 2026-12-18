//! `import random`: Python's random module, compiled to the runtime's copy
//! of CPython's generator and algorithms. `shuffle` changes a list in place,
//! so only a helper does it, on a list it made. What each function answers,
//! seeded, is checked against CPython by tests/stdlib.mjs.

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

#[test]
fn each_function_compiles_to_its_runtime_copy_by_either_import() {
    let js = compiles(
        r#"import random
from random import choice, randint as roll
from spidder import component, state, button, div, p

FACES = ["a", "b", "c"]

@component
def App():
    n, set_n = state(1)
    return div(
        button("Roll", on_click=lambda: set_n(roll(1, 6))),
        p(str(random.random()), str(random.uniform(1, 2)), str(random.randrange(10)), str(random.randrange(0, 10, 2))),
        p(choice(FACES), str(random.sample(FACES, 2)), str(random.sample(FACES, k=2, counts=[1, 1, 1]))),
        p(str(random.choices(FACES)), str(random.choices(FACES, [1, 2, 3], k=4)), str(random.choices(FACES, cum_weights=[1, 2, 3]))),
        p(str(random.getrandbits(8))),
    )
"#,
    );
    assert!(js.contains("set_n(__rt.pyRandomRandint(1, 6))"), "{js}");
    assert!(js.contains("__rt.pyRandomRandom()"), "{js}");
    assert!(js.contains("__rt.pyRandomUniform(1, 2)"), "{js}");
    // Left out, `stop` and `step` are None, as CPython tells "not given" from 1.
    assert!(js.contains("__rt.pyRandomRandrange(10, null, null)"), "{js}");
    assert!(js.contains("__rt.pyRandomRandrange(0, 10, 2)"), "{js}");
    assert!(js.contains("__rt.pyRandomChoice(FACES)"), "{js}");
    assert!(js.contains("__rt.pyRandomSample(FACES, 2, null)"), "{js}");
    assert!(js.contains("__rt.pyRandomSample(FACES, 2, [1, 1, 1])"), "{js}");
    assert!(js.contains("__rt.pyRandomChoices(FACES, null, null, 1)"), "{js}");
    assert!(js.contains("__rt.pyRandomChoices(FACES, [1, 2, 3], null, 4)"), "{js}");
    assert!(js.contains("__rt.pyRandomChoices(FACES, null, [1, 2, 3], 1)"), "{js}");
    assert!(js.contains("__rt.pyRandomGetrandbits(8)"), "{js}");
}

#[test]
fn a_helper_seeds_and_shuffles_a_list_it_made() {
    let js = compiles(
        r#"import random
from spidder import component, p

def deal(cards, seed):
    random.seed(seed)
    mine = list(cards)
    random.shuffle(mine)
    return mine[:2]

@component
def App():
    return p(str(deal(["a", "b", "c"], 7)))
"#,
    );
    assert!(js.contains("__rt.pyRandomSeed(seed);"), "{js}");
    assert!(js.contains("__rt.pyRandomShuffle(mine);"), "{js}");
}

#[test]
fn shuffling_a_list_the_helper_did_not_make_says_to_shuffle_a_copy() {
    let report = error(
        r#"import random
from spidder import component, p

def mix(items):
    random.shuffle(items)
    return items

@component
def App():
    return p(str(mix([1, 2])))
"#,
    );
    assert!(report.contains("`shuffle(items)` changes `items`, which this function did not make"), "{report}");
    assert!(report.contains("Change a copy: `mine = list(items)`"), "{report}");

    let report = error(
        "import random\nfrom spidder import component, p\n\ndef mix():\n    d = {}\n    random.shuffle(d)\n    return d\n\n@component\ndef App():\n    return p(str(mix()))\n",
    );
    assert!(report.contains("`shuffle()` takes a list, and `d` is a dict"), "{report}");
}

#[test]
fn shuffling_a_live_value_is_a_compile_error_that_offers_a_shuffled_copy() {
    let report = error(
        r#"from random import shuffle
from spidder import component, state, button

@component
def App():
    cards, set_cards = state([1, 2, 3])
    return button("Mix", on_click=lambda: shuffle(cards))
"#,
    );
    assert!(report.contains("`shuffle()` changes a list in place"), "{report}");
    assert!(report.contains("For a shuffled copy, use `sample(items, len(items))`"), "{report}");
}

#[test]
fn a_mistake_in_a_call_is_a_compile_error_in_python_terms() {
    let check = |body: &str, wanted: &str| {
        let source = format!(
            "import random\nfrom spidder import component, p\n\nFACES = [1]\n\n@component\ndef App():\n    return p(str({body}))\n"
        );
        let report = error(&source);
        assert!(report.contains(wanted), "{body}: {report}");
    };
    check("random.choices(FACES, [1], 3)", "`choices()` takes 2 argument(s) by position, found 3: give `cum_weights=` and `k=` by name");
    check("random.sample(FACES, 1, [1])", "give `counts=` by name");
    check("random.randint(1)", "`randint()` needs `b`");
    check("random.gauss(0, 1)", "`gauss` from `random` is not supported yet");
}

#[test]
fn an_app_that_does_not_use_random_keeps_none_of_it() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let plain = bundle("import math\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(math.sqrt(2)))\n");
    assert!(!plain.contains("pyRandom") && !plain.contains("randomWord"), "{plain}");
    let dice = bundle("from random import randint\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(randint(1, 6)))\n");
    // The generator, and randint's steps; not sample's or choices'.
    assert!(dice.contains("function pyRandomRandint(") && dice.contains("function randomWord("), "{dice}");
    assert!(!dice.contains("pyRandomSample") && !dice.contains("randomBisect"), "{dice}");
}
