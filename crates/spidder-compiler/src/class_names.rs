//! A class name that gives no style: misspelled, or not one of Tailwind's.
//!
//! `button["bg-bleu-500 text-white"]("Save")` builds, and the button has no
//! background. Nothing on the page says why.
//!
//! A name of the app's own gives no style either, and is no mistake: `row`,
//! for a test to find. So a name is reported in two cases only:
//!
//! - **It is one slip from a name Tailwind has.** The warning names that one.
//!   [`Table::nearest`] says what counts as a slip.
//! - **It has a `:`,** as in `dm:h-12`. Only Tailwind's names have one.
//!
//! In both, Tailwind itself is asked first, and what it makes a style for is
//! never reported. That takes 50 ms or more, so it is asked only about names
//! that would be reported: nearly all others are in a list of its names,
//! `vendor/tailwind-classes.txt`, which `tools/tailwind-classes.mjs` writes.
//!
//! Classes are read where they are given: `div["..."]`, `className=` and
//! `class_name=`. From there, names are followed to the strings they stand
//! for, in this file or another of the project's. A name put together from
//! pieces is not whole anywhere, so it is left to `lint`.

use std::cell::Cell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, Expr, ExprContext, Stmt};
use ruff_text_size::Ranged;

use crate::analyse::ELEMENTS;
use crate::fields::{shown, Source};
use crate::lint::Warning;

/// How far a name is followed, and how deep one class expression goes.
const DEEPEST: usize = 16;

/// The most steps one class expression takes. Real ones take a few: this is
/// for code where each name stands for many others.
const MOST_STEPS: usize = 20_000;

/// The warnings for each file, in the order of `sources`: for its classes,
/// and for the names in its styles (`style_names`).
pub fn warnings(sources: &[Source]) -> Vec<Vec<Warning>> {
    let nothing = || sources.iter().map(|_| Vec::new()).collect::<Vec<_>>();
    crate::lint::apart("class names", nothing, || {
        let Given { classes, styles } = given(sources);
        // A Tailwind of the user's own may have other names.
        let own = std::env::var_os("SPIDDER_TAILWIND").is_some();
        let mut found = if own { nothing() } else { judge(classes) };
        for (found, names) in found.iter_mut().zip(styles) {
            found.extend(names.iter().filter_map(crate::style_names::warning));
        }
        found
    })
}

// --- Which names give no style ---------------------------------------------

/// A class name in a file, or a name in a style's dict.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Word {
    pub at: u32,
    /// How long it is there. None when it is not written there as it is,
    /// such as one with an escape in it: then `at` is its string.
    pub len: Option<u32>,
    pub name: String,
}

/// A name that isn't in the list.
struct Doubt {
    /// What it may have been meant to be, the likeliest first.
    guesses: Vec<String>,
    /// The name without what is before its last `:`.
    base: String,
}

fn judge(words: Vec<Vec<Word>>) -> Vec<Vec<Warning>> {
    let table = Table::get();
    let mut doubts: HashMap<&str, Doubt> = HashMap::new();
    let mut seen = HashSet::new();
    for word in words.iter().flatten() {
        if seen.insert(word.name.as_str())
            && let Some(doubt) = table.doubt(&word.name)
        {
            doubts.insert(&word.name, doubt);
        }
    }
    let mut asked: BTreeSet<String> = doubts.keys().map(|name| name.to_string()).collect();
    asked.extend(doubts.values().flat_map(|doubt| doubt.guesses.iter().chain([&doubt.base])).cloned());
    // Without an answer there is nothing to say: a build says what is wrong.
    let made = if asked.is_empty() { Some(HashSet::new()) } else { crate::cli::tailwind::with_a_style(asked) };
    let Some(made) = made else { return words.iter().map(|_| Vec::new()).collect() };

    let report = |word: &Word| {
        let name = word.name.as_str();
        let doubt = doubts.get(name).filter(|_| !made.contains(name))?;
        let guess = doubt.guesses.iter().find(|guess| made.contains(*guess));
        let before = name.strip_suffix(doubt.base.as_str()).unwrap_or("");
        let (name, base) = (shown(name), shown(&doubt.base));
        let message = match guess {
            Some(guess) => format!("Tailwind has no class `{name}`, did you mean `{guess}`?"),
            None if before.is_empty() => return None,
            None if base.is_empty() => format!("`{name}` has no class after it, so it gives no style"),
            None if made.contains(&doubt.base) => {
                let before = shown(before);
                format!("Tailwind has `{base}`, but not with `{before}` before it, so `{name}` gives no style")
            }
            None => format!("Tailwind has no class `{base}`, so `{name}` gives no style"),
        };
        let suggestion = guess.filter(|_| word.len.is_some()).cloned();
        Some(Warning { at: word.at, len: word.len, code: "unknown-class", message, suggestion })
    };
    words.iter().map(|words| words.iter().filter_map(report).collect()).collect()
}

/// `md:hover:bg-red-500` as its variants and the class after them.
fn split(name: &str) -> (Vec<&str>, &str) {
    let (mut variants, mut depth, mut from) = (Vec::new(), 0, 0);
    for (at, c) in name.bytes().enumerate() {
        match c {
            b'[' | b'(' => depth += 1,
            b']' | b')' => depth -= 1,
            b':' if depth == 0 => {
                variants.push(&name[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    (variants, &name[from..])
}

/// `!p-4` or `p-4!`, which is the older and the newer way to say "important",
/// as what is around the class and the class.
fn important(base: &str) -> (&str, &str, &str) {
    let (before, base) = if let Some(rest) = base.strip_prefix('!') { ("!", rest) } else { ("", base) };
    let (base, after) = if let Some(rest) = base.strip_suffix('!') { (rest, "!") } else { (base, "") };
    (before, base, after)
}

/// Variants with a value of the app's own after them, as in `min-[50rem]:`.
const TAKE_A_VALUE: [&str; 13] = [
    "has-", "data-", "aria-", "supports-", "min-", "max-", "@", "@min-", "@max-", "nth-", "nth-last-", "nth-of-type-",
    "nth-last-of-type-",
];

/// `98` and `[0.14]`, after the `/` of a colour or a text size.
fn is_own_modifier(modifier: &str) -> bool {
    own_value(modifier) == Some("") || (modifier.len() <= 5 && is_number(modifier, true))
}

/// What is before the brackets a name ends with: `p-` for `p-[3px]`. None
/// when there are none, or they are empty or not closed.
fn own_value(name: &str) -> Option<&str> {
    let at = name.find(['[', '('])?;
    let mut open = Vec::new();
    for (i, c) in name[at..].char_indices() {
        match c {
            '[' => open.push(']'),
            '(' => open.push(')'),
            ']' | ')' if open.pop() != Some(c) => return None,
            _ => {}
        }
        // The first one has to be closed by the last character.
        if open.is_empty() && at + i + c.len_utf8() < name.len() {
            return None;
        }
    }
    (open.is_empty() && name.len() > at + 2).then_some(&name[..at])
}

/// `group` and `peer/email` mark an element for `group-hover:` and
/// `peer-checked/email:` elsewhere. They give no style, and aren't meant to.
fn is_marker(base: &str) -> bool {
    let after = base.strip_prefix("group").or(base.strip_prefix("peer"));
    after.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Class names that have the same endings: `bg-red bg-blue` and `50 100`.
struct Line {
    ends: Vec<&'static str>,
    /// What can come after a `/`: `40` in `bg-red-50/40`.
    modifiers: Vec<&'static str>,
    /// Whole numbers can stand for an ending too, or quarters.
    whole: bool,
    quarters: bool,
}

/// `vendor/tailwind-classes.txt`.
struct Table {
    variants: Vec<Name>,
    lines: Vec<Line>,
    /// Each beginning, with the lines it is in. `flex` has the beginning "".
    starts: Vec<(&'static str, Vec<usize>)>,
    index: HashMap<&'static str, usize>,
}

impl Table {
    fn get() -> &'static Table {
        static TABLE: OnceLock<Table> = OnceLock::new();
        TABLE.get_or_init(|| Table::read(include_str!("../vendor/tailwind-classes.txt")))
    }

    fn read(text: &'static str) -> Table {
        let mut rows = text.lines().filter(|line| !line.starts_with('#'));
        let variants = rows.next().unwrap_or("").split(' ').map(|name| Name::new(name.to_string())).collect();
        let mut table = Table { variants, lines: Vec::new(), starts: Vec::new(), index: HashMap::new() };
        for row in rows {
            let mut fields = row.split('|');
            let mut next = || fields.next().unwrap_or("");
            let (starts, ends, modifiers, step) = (next(), next(), next(), next());
            for start in starts.split(' ') {
                let place = *table.index.entry(start).or_insert_with(|| {
                    table.starts.push((start, Vec::new()));
                    table.starts.len() - 1
                });
                table.starts[place].1.push(table.lines.len());
            }
            table.lines.push(Line {
                ends: ends.split(' ').collect(),
                modifiers: modifiers.split(' ').filter(|modifier| !modifier.is_empty()).collect(),
                whole: !step.is_empty(),
                quarters: step == "0.25",
            });
        }
        table
    }

    /// Whether Tailwind has the class `name`, as far as the list goes: no
    /// means that it may.
    fn has(&self, name: &str) -> bool {
        let (variants, base) = split(name);
        let (_, base, _) = important(base);
        variants.iter().all(|variant| self.variants.iter().any(|name| name.text == *variant))
            && (self.has_class(base, None)
                || base.rsplit_once('/').is_some_and(|(base, modifier)| self.has_class(base, Some(modifier))))
    }

    /// Whether a name is one of Tailwind's but for a value of the app's own:
    /// `dark:ring-white/[0.14]`, `[&_svg]:size-4`, `group-hover/bar:h-1.5`.
    /// The list can't have those, and only the value could be wrong. To ask
    /// about them would start Tailwind once more in most builds.
    fn has_with_own_value(&self, variants: &[&str], class: &str) -> bool {
        let takes = |class: &str| match own_value(class) {
            // `[mask-type:alpha]`, `grid-cols-[1fr_20rem]`
            Some("") => class.contains(':'),
            Some(start) => start.strip_suffix('-').is_some_and(|start| self.index.contains_key(start)),
            None => false,
        };
        // `bg-[#0b0b0f]/80`
        let faded = class.rsplit_once('/').filter(|(_, modifier)| is_own_modifier(modifier));
        variants.iter().all(|variant| self.has_variant(variant))
            && (self.has(class) || takes(class) || faded.is_some_and(|(class, _)| takes(class)))
    }

    fn has_variant(&self, variant: &str) -> bool {
        if self.variants.iter().any(|name| name.text == variant) {
            return true;
        }
        let plain = |name: &str| !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_');
        // `group-hover/bar`, where `group/bar` marks the element.
        if let Some((of, name)) = variant.rsplit_once('/')
            && ["group-", "peer-", "@"].iter().any(|start| of.starts_with(start))
            && plain(name)
        {
            return self.has_variant(of);
        }
        let of = ["group-", "peer-", "not-", "in-"];
        let variant = of.iter().fold(variant, |variant, of| variant.strip_prefix(of).unwrap_or(variant));
        // `data-active`, for the app's own `data-active`
        variant.strip_prefix("data-").is_some_and(plain)
            // `[&_svg]`, `has-[input:checked]`, `group-data-[state=open]`
            || own_value(variant).is_some_and(|start| start.is_empty() || TAKE_A_VALUE.contains(&start))
    }

    fn has_class(&self, base: &str, modifier: Option<&str>) -> bool {
        let (start, end) = match base.rfind('-') {
            Some(dash) if dash > 0 => (&base[..dash], &base[dash + 1..]),
            _ => ("", base),
        };
        let Some(place) = self.index.get(start) else { return false };
        self.starts[*place].1.iter().map(|line| &self.lines[*line]).any(|line| match modifier {
            None => line.ends.contains(&end) || (line.whole && is_number(end, line.quarters)),
            Some(modifier) => {
                let takes = !line.modifiers.is_empty() && is_own_modifier(modifier);
                line.ends.contains(&end) && (takes || line.modifiers.contains(&modifier))
            }
        })
    }

    /// Why `name` may be a mistake. None when it is not one, or could be a
    /// name of the app's own.
    fn doubt(&self, name: &str) -> Option<Doubt> {
        let (variants, whole) = split(name);
        let (before, class, after) = important(whole);
        if self.has(name) || is_marker(class) || self.has_with_own_value(&variants, class) {
            return None;
        }
        let guesses = self.guesses(&variants, before, class, after);
        (!guesses.is_empty() || !variants.is_empty()).then(|| Doubt { guesses, base: whole.to_string() })
    }

    /// What a name may have been meant to be, the likeliest first. Not all of
    /// them are Tailwind's: it is asked.
    fn guesses(&self, variants: &[&str], before: &str, class: &str, after: &str) -> Vec<String> {
        // What is in brackets is the app's own, and can't be guessed.
        if class.contains(['[', '(']) {
            return Vec::new();
        }
        // `bg-bleu-500/40`: the part after the `/` stays as it is.
        let (bare, modifier) = class.rfind('/').map_or((class, ""), |slash| class.split_at(slash));
        let (minus, bare) = bare.strip_prefix('-').map_or(("", bare), |rest| ("-", rest));
        let right_class = self.nearest(bare, variants.is_empty()).map(|class| format!("{minus}{class}{modifier}"));
        let right_variants = self.right_variants(variants);
        let written: String = variants.iter().map(|variant| format!("{variant}:")).collect();
        let (class, right_class) = (Some(class), right_class.as_deref());
        [(Some(&written), right_class), (right_variants.as_ref(), class), (right_variants.as_ref(), right_class)]
            .into_iter()
            .filter_map(|(variants, class)| Some(format!("{}{before}{}{after}", variants?, class?)))
            .collect()
    }

    /// The variants, with the ones that are a slip put right. None if none is.
    fn right_variants(&self, variants: &[&str]) -> Option<String> {
        let mut wrong = false;
        let mut right = String::new();
        for variant in variants {
            let known = variant.contains(['[', '(']) || self.variants.iter().any(|name| name.text == *variant);
            // `dm` could be `md`, or `dark`.
            let slip = !known && variant.len() > 2;
            let meant = slip.then(|| nearest(variant, &self.variants, &Spoken::default())).flatten();
            wrong |= meant.is_some();
            right.push_str(meant.map_or(variant, |(name, _)| &name.text));
            right.push(':');
        }
        wrong.then_some(right)
    }

    /// The class `word` is a slip of. `alone` is for a name with nothing
    /// before it: if that is a single word, it is more likely to be a name of
    /// the app's own, so it has to be longer, and closer.
    fn nearest(&self, word: &str, alone: bool) -> Option<String> {
        let written = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '.';
        if word.len() < 4
            || !word.starts_with(|c: char| c.is_ascii_alphabetic())
            || !word.ends_with(|c: char| c.is_ascii_alphanumeric())
            || !word.chars().all(written)
        {
            return None;
        }
        let alone = alone && !word.contains('-');
        if alone && word.len() < 5 {
            return None;
        }
        static NAMES: OnceLock<(Vec<Name>, Spoken)> = OnceLock::new();
        let (names, spoken) = NAMES.get_or_init(|| (self.names(), self.spoken()));
        let (right, slips) = nearest(word, names, spoken)?;
        // `cards` is not a slip of a `card`, nor `collapsed` of `collapse`.
        let right = right.text.as_str();
        let adds = |one: &str, more: &str, end| more.strip_suffix(end) == Some(one);
        let past = right.ends_with('e') && adds(right, word, "d");
        let other_form = past || adds(word, right, "s") || adds(right, word, "s");
        let slip = !is_another_word(word, right) && (!alone || (slips == 1 && !other_form));
        slip.then(|| right.to_string())
    }

    /// Every name in the list.
    fn names(&self) -> Vec<Name> {
        let starts = self.starts.iter().filter(|(start, _)| !start.starts_with('-'));
        let names = starts.flat_map(|(start, lines)| {
            let ends = lines.iter().flat_map(|line| &self.lines[*line].ends);
            ends.map(move |end| if start.is_empty() { end.to_string() } else { format!("{start}-{end}") })
        });
        names.map(Name::new).collect()
    }

    fn spoken(&self) -> Spoken {
        let mut spoken = Spoken::default();
        for (start, lines) in &self.starts {
            let ends = lines.iter().flat_map(|line| self.lines[*line].ends.iter().copied());
            let mut parts = start.trim_start_matches('-').split('-').filter(|part| !part.is_empty());
            match parts.next() {
                Some(first) => {
                    spoken.first.insert(first);
                    spoken.later.extend(parts.chain(ends));
                }
                None => spoken.first.extend(ends),
            }
        }
        spoken
    }
}

/// A name of Tailwind's, for a slip to be looked for.
struct Name {
    text: String,
    letters: u32,
}

impl Name {
    fn new(text: String) -> Name {
        Name { letters: letters(&text), text }
    }
}

/// The parts Tailwind's names are made of, at the start and after it.
#[derive(Default)]
struct Spoken {
    first: HashSet<&'static str>,
    later: HashSet<&'static str>,
}

fn is_number(end: &str, quarters: bool) -> bool {
    let (whole, part) = end.split_once('.').map_or((end, None), |(whole, part)| (whole, Some(part)));
    !whole.is_empty()
        && whole.len() <= 6
        && whole.bytes().all(|c| c.is_ascii_digit())
        && (whole == "0" || !whole.starts_with('0'))
        && part.is_none_or(|part| quarters && matches!(part, "25" | "5" | "75"))
}

/// The one of `names` that `word` is a slip of, and how many slips it takes.
/// Of two as near, it is the one with more of the word at its ends.
fn nearest<'n>(word: &str, names: &'n [Name], spoken: &Spoken) -> Option<(&'n Name, usize)> {
    let letters = letters(word);
    names
        .iter()
        // Two changes touch four different letters at most.
        .filter(|name| word.len().abs_diff(name.text.len()) <= 2 && (letters ^ name.letters).count_ones() <= 4)
        .filter_map(|name| Some((name, slips(word, &name.text, spoken)?)))
        .min_by_key(|(name, slips)| (*slips, word.len() - in_common(word, &name.text), name.text.len()))
}

/// Whether `word` starts with a short word of its own, and not a slip of the
/// one `right` starts with: `mark-none` and `mask-none`, `clock` and `block`.
/// It is one if a letter is another, and not one beside it on the keyboard.
fn is_another_word(word: &str, right: &str) -> bool {
    let first = |name: &str| name.split('-').next().unwrap_or("").to_string();
    let (word, right) = (first(word), first(right));
    let mut other = word.chars().zip(right.chars()).filter(|(a, b)| a != b);
    let (Some((a, b)), None) = (other.next(), other.next()) else { return false };
    word.len() == right.len() && word.len() <= 5 && !are_neighbours(a, b)
}

/// Whether two letters are beside each other on a keyboard.
fn are_neighbours(a: char, b: char) -> bool {
    let place = |c| {
        let mut rows = ["qwertyuiop", "asdfghjkl", "zxcvbnm"].iter().enumerate();
        rows.find_map(|(row, keys)| Some((row, keys.find(c)?)))
    };
    let (Some(a), Some(b)) = (place(a), place(b)) else { return false };
    a.0.abs_diff(b.0) <= 1 && a.1.abs_diff(b.1) <= 1
}

/// Which letters are in `word`, a bit for each.
fn letters(word: &str) -> u32 {
    word.bytes().filter(u8::is_ascii_lowercase).fold(0, |all, c| all | 1 << (c - b'a'))
}

/// How much of the shorter word is at the start and the end of the other.
fn in_common(a: &str, b: &str) -> usize {
    let start = a.bytes().zip(b.bytes()).take_while(|(a, b)| a == b).count();
    let rest = a.len().min(b.len()) - start;
    start + a.bytes().rev().zip(b.bytes().rev()).take(rest).take_while(|(a, b)| a == b).count()
}

/// How many slips make `word` out of `right`: 1 or 2. None if it takes more,
/// or if `word` looks like something else that was meant.
///
/// A dash left out, or in another place, is one slip. Otherwise only one part
/// between the dashes may differ, and only a little: with two of its letters
/// changed, a short part is another word (`animate-in`, `animate-spin`). Nor
/// is a part a slip that Tailwind has in that place: whoever writes `bg-light`
/// thought of `font-light`, and not of `bg-right`.
fn slips(word: &str, right: &str, spoken: &Spoken) -> Option<usize> {
    if word == right {
        return None;
    }
    if word.bytes().filter(|c| *c != b'-').eq(right.bytes().filter(|c| *c != b'-')) {
        return Some(1);
    }
    let mut parts = word.split('-').zip(right.split('-')).enumerate().filter(|(_, (a, b))| a != b);
    if word.split('-').count() != right.split('-').count() {
        // `flex0col`: the key beside the dash. The end of a number is no slip.
        return distance(word, right, 1).filter(|_| !right.ends_with(|c: char| c.is_ascii_digit()));
    }
    let (Some((place, (a, b))), None) = (parts.next(), parts.next()) else { return None };
    let numeric = |part: &str| part.bytes().all(|c| c.is_ascii_digit() || c == b'.');
    let known = if place == 0 { &spoken.first } else { &spoken.later };
    if numeric(a) || numeric(b) || known.contains(a) {
        return None;
    }
    let most = match a.len().min(b.len()) {
        0..=2 => 0,
        3..=5 => 1,
        _ => 2,
    };
    let slips = distance(a, b, 2)?;
    (slips <= most || (slips == 1 && a.len() == 2 && b.len() == 2 && letters(a) == letters(b))).then_some(slips)
}

/// How many letters to change, add, leave out or swap with the next one to
/// make `a` out of `b`. None if it is more than `most`.
fn distance(a: &str, b: &str, most: usize) -> Option<usize> {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len().abs_diff(b.len()) > most {
        return None;
    }
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let mut least = (last[j] + 1).min(row[j - 1] + 1).min(last[j - 1] + usize::from(a[i - 1] != b[j - 1]));
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                least = least.min(before[j - 2] + 1);
            }
            row.push(least);
        }
        (before, last) = (last, row);
    }
    Some(last[b.len()]).filter(|distance| *distance <= most)
}

// --- Where the names are ----------------------------------------------------

/// The names that each file's elements are given, in the order of the files.
struct Given {
    classes: Vec<Vec<Word>>,
    /// `font_size`, in `style={"font_size": 20}`.
    styles: Vec<Vec<Word>>,
}

/// Every name in each file, in order, but those of the library.
fn given(sources: &[Source]) -> Given {
    // spidder-ui is long, and its class names are not the app's to change.
    let parsed: Vec<_> = sources
        .iter()
        .map(|source| (!source.library).then(|| ruff_python_parser::parse_module(source.text).ok()).flatten())
        .collect();
    let bodies = parsed.iter().map(|parsed| parsed.as_ref().map_or(&[][..], |parsed| parsed.suite()));
    let files: Vec<File> = sources.iter().zip(bodies).map(|(source, body)| File::new(source, body)).collect();
    let nothing = || files.iter().map(|_| Vec::new()).collect();
    let mut found = Given { classes: nothing(), styles: nothing() };
    for (index, file) in files.iter().enumerate().filter(|(_, file)| !file.library) {
        let mut reader = Reader {
            files: &files,
            file: index,
            frames: Vec::new(),
            found: &mut found,
            read: HashSet::new(),
            steps: Cell::new(0),
        };
        reader.visit_body(file.body);
    }
    // A string that several elements use is read once for each.
    let all = found.classes.iter_mut().zip(&files).chain(found.styles.iter_mut().zip(&files));
    for (words, file) in all {
        words.sort();
        words.dedup();
        if file.library {
            words.clear();
        }
    }
    found
}

struct File<'a> {
    text: &'a str,
    body: &'a [Stmt],
    library: bool,
    names: Frame<'a>,
    /// Each name it has from another file of the project, with its name there.
    imports: HashMap<&'a str, (usize, &'a str)>,
}

impl<'a> File<'a> {
    fn new(source: &Source<'a>, body: &'a [Stmt]) -> File<'a> {
        let mut imports = HashMap::new();
        for stmt in body {
            let Stmt::ImportFrom(import) = stmt else { continue };
            let from = import.module.as_ref().map_or("", |name| name.as_str());
            let written = ".".repeat(import.level as usize) + from;
            let Some((_, index)) = source.deps.iter().find(|(name, _)| *name == written) else { continue };
            for alias in &import.names {
                let local = alias.asname.as_ref().unwrap_or(&alias.name);
                imports.insert(local.as_str(), (*index, alias.name.as_str()));
            }
        }
        File { text: source.text, body, library: source.library, names: Frame::of(body), imports }
    }
}

/// The names a function or a file gives a value.
#[derive(Default)]
struct Frame<'a> {
    /// `CARD = "rounded-xl p-6"`: every value it is given.
    values: HashMap<&'a str, Vec<&'a Expr>>,
    /// Parameters, loop variables, states: names whose value isn't written
    /// beside them.
    other: HashSet<&'a str>,
}

impl<'a> Frame<'a> {
    fn of(body: &'a [Stmt]) -> Frame<'a> {
        let mut frame = Frame::default();
        frame.visit_body(body);
        frame
    }

    fn takes(&mut self, parameters: &'a ast::Parameters) {
        self.other.extend(parameters.iter().map(|parameter| parameter.name().as_str()));
    }
}

impl<'a> Visitor<'a> for Frame<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        let mut gives = |target: &'a Expr, value: &'a Expr| match target {
            Expr::Name(name) => self.values.entry(name.id.as_str()).or_default().push(value),
            target => self.visit_expr(target),
        };
        match stmt {
            Stmt::Assign(assign) => {
                assign.targets.iter().for_each(|target| gives(target, &assign.value));
                self.visit_expr(&assign.value);
            }
            Stmt::AnnAssign(ast::StmtAnnAssign { target, value: Some(value), .. }) => {
                gives(target, value);
                self.visit_expr(value);
            }
            Stmt::FunctionDef(function) => drop(self.other.insert(function.name.as_str())),
            Stmt::ClassDef(class) => drop(self.other.insert(class.name.as_str())),
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Name(name) if name.ctx != ExprContext::Load => drop(self.other.insert(name.id.as_str())),
            // Their names are their own.
            Expr::Lambda(_) | Expr::ListComp(_) | Expr::SetComp(_) | Expr::DictComp(_) | Expr::Generator(_) => {}
            _ => visitor::walk_expr(self, expr),
        }
    }
}

/// Where an expression is: its file, and how many of the frames it sees.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Scope {
    file: usize,
    frames: usize,
}

/// Whether something may be joined to a string with no space between, which
/// makes its first or last name a piece of one.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
struct Joined {
    start: bool,
    end: bool,
}

/// What an expression has at its start or end.
#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Space,
    /// It can be the empty string, so what is on its other side counts.
    Nothing,
    /// A letter, or it can't be told.
    Letter,
}

impl Edge {
    fn of(text: &str, start: bool) -> Edge {
        match if start { text.chars().next() } else { text.chars().next_back() } {
            None => Edge::Nothing,
            Some(c) if c.is_whitespace() => Edge::Space,
            Some(_) => Edge::Letter,
        }
    }

    /// Whether what is beside it may be joined to a name. `outside` is whether
    /// what is on its other side would be.
    fn joins(self, outside: bool) -> bool {
        self == Edge::Letter || (self == Edge::Nothing && outside)
    }
}

struct Reader<'a, 'r> {
    files: &'r [File<'a>],
    file: usize,
    frames: Vec<Frame<'a>>,
    found: &'r mut Given,
    /// What was read of the classes at hand. `look = look + " p-4"` names
    /// itself, and need not be read again for it.
    read: HashSet<(*const Expr, Scope, Joined)>,
    steps: Cell<usize>,
}

/// A piece of a string, and where it is in the file.
struct Piece<'a> {
    text: &'a str,
    at: usize,
    /// It is in the file as it is here, with no escape in it.
    exact: bool,
}

enum Part<'a> {
    Text(Vec<Piece<'a>>),
    Hole(&'a ast::InterpolatedElement),
}

impl<'a> Reader<'a, '_> {
    /// The class names in what an element is given as its classes.
    fn given(&mut self, classes: &'a Expr) {
        let scope = Scope { file: self.file, frames: self.frames.len() };
        self.read.clear();
        self.steps.set(0);
        self.read(classes, scope, Joined::default(), 0);
    }

    /// The names in what an element is given as its `style=`.
    fn styled(&mut self, style: &'a Expr) {
        let scope = Scope { file: self.file, frames: self.frames.len() };
        self.steps.set(0);
        self.style(style, scope, 0);
    }

    /// The names in a dict, and in the ones it is made of: `BASE`, in
    /// `{**BASE, "color": "red"}` and in `BASE | {"color": "red"}`.
    fn style(&mut self, style: &'a Expr, scope: Scope, depth: usize) {
        for (style, scope) in self.values(style, scope, depth) {
            match style {
                Expr::Dict(dict) => {
                    for item in &dict.items {
                        match &item.key {
                            Some(Expr::StringLiteral(key)) => {
                                let mut parts = key.value.iter().map(|part| self.piece(scope.file, part));
                                let (Some(first), more) = (parts.next(), parts.next().is_some()) else { continue };
                                let len = (first.exact && !more).then_some(first.text.len() as u32);
                                let name = key.value.to_str().to_string();
                                self.found.styles[scope.file].push(Word { at: first.at as u32, len, name });
                            }
                            Some(_) => {}
                            None => self.style(&item.value, scope, depth + 1),
                        }
                    }
                }
                Expr::BinOp(ast::ExprBinOp { left, right, op: ast::Operator::BitOr, .. }) => {
                    self.style(left, scope, depth + 1);
                    self.style(right, scope, depth + 1);
                }
                // `dict(color="red")`
                Expr::Call(call) if call.func.as_name_expr().is_some_and(|name| name.id == "dict") => {
                    for name in call.arguments.keywords.iter().filter_map(|keyword| keyword.arg.as_ref()) {
                        let (at, len) = (name.start().to_u32(), Some(name.as_str().len() as u32));
                        self.found.styles[scope.file].push(Word { at, len, name: name.to_string() });
                    }
                }
                _ => {}
            }
        }
    }

    /// Whether to stop here: too deep, or after too many steps.
    fn is_enough(&self, depth: usize) -> bool {
        self.steps.set(self.steps.get() + 1);
        depth > DEEPEST || self.steps.get() > MOST_STEPS
    }

    fn read(&mut self, expr: &'a Expr, scope: Scope, joined: Joined, depth: usize) {
        for (expr, scope) in self.values(expr, scope, depth) {
            if !self.read.insert((expr, scope, joined)) {
                continue;
            }
            match expr {
                Expr::StringLiteral(string) => {
                    let pieces = string.value.iter().map(|part| self.piece(scope.file, part)).collect();
                    self.names(scope.file, pieces, joined);
                }
                Expr::FString(string) => self.f_string(string, scope, joined, depth),
                Expr::BinOp(ast::ExprBinOp { left, right, op: ast::Operator::Add, .. }) => {
                    let end = self.edge(right, scope, true, depth).joins(joined.end);
                    let start = self.edge(left, scope, false, depth).joins(joined.start);
                    self.read(left, scope, Joined { end, ..joined }, depth + 1);
                    self.read(right, scope, Joined { start, ..joined }, depth + 1);
                }
                Expr::BoolOp(either) => {
                    either.values.iter().for_each(|value| self.read(value, scope, joined, depth + 1));
                }
                Expr::Call(call) => self.call(call, scope, joined, depth),
                _ => {}
            }
        }
    }

    fn call(&mut self, call: &'a ast::ExprCall, scope: Scope, joined: Joined, depth: usize) {
        let given = &call.arguments.args;
        match &*call.func {
            Expr::Name(name) if name.id == "merge_classes" => {
                given.iter().for_each(|classes| self.read(classes, scope, Joined::default(), depth + 1));
            }
            // `" ".join(["p-4", tone])`
            Expr::Attribute(ast::ExprAttribute { value, attr, .. }) if attr == "join" => {
                let with = value.as_string_literal_expr().map_or("", |with| with.value.to_str());
                let spaced = !with.is_empty() && with.trim().is_empty();
                let list = match given.first() {
                    Some(Expr::List(list)) if spaced => &list.elts,
                    Some(Expr::Tuple(list)) if spaced => &list.elts,
                    _ => return,
                };
                list.iter().for_each(|classes| self.read(classes, scope, joined, depth + 1));
            }
            _ => {}
        }
    }

    /// What `expr` can be, as it is written: names are followed to their
    /// values, and `TONES[tone]` to what is in `TONES`.
    fn values(&self, expr: &'a Expr, scope: Scope, depth: usize) -> Vec<(&'a Expr, Scope)> {
        let mut found = Vec::new();
        let mut seen: HashSet<(*const Expr, Scope)> = HashSet::new();
        let mut next = vec![(expr, scope)];
        while let Some((expr, scope)) = next.pop() {
            if self.is_enough(depth) {
                break;
            }
            if !seen.insert((expr, scope)) {
                continue;
            }
            match expr {
                Expr::Name(name) => next.extend(self.named(name.id.as_str(), scope)),
                Expr::If(either) => next.extend([(&*either.body, scope), (&*either.orelse, scope)]),
                Expr::Subscript(item) => next.extend(self.items(&item.value, &item.slice, scope, depth)),
                // `TONES.get(tone, "bg-zinc-100")`
                Expr::Call(call) => match (&*call.func, &*call.arguments.args) {
                    (Expr::Attribute(of), [key, default @ ..]) if of.attr.as_str() == "get" => {
                        next.extend(self.items(&of.value, key, scope, depth));
                        next.extend(default.iter().map(|value| (value, scope)));
                    }
                    _ => found.push((expr, scope)),
                },
                _ => found.push((expr, scope)),
            }
        }
        found
    }

    /// What `of[key]` can be.
    fn items(&self, of: &'a Expr, key: &'a Expr, scope: Scope, depth: usize) -> Vec<(&'a Expr, Scope)> {
        let key = key.as_string_literal_expr().map(|key| key.value.to_str());
        let mut found = Vec::new();
        for (value, scope) in self.values(of, scope, depth + 1) {
            let items: Vec<&Expr> = match value {
                Expr::Dict(dict) => {
                    let named = |item: &&ast::DictItem| {
                        let name = item.key.as_ref().and_then(Expr::as_string_literal_expr);
                        name.is_none_or(|name| key.is_none_or(|key| name.value.to_str() == key))
                    };
                    dict.items.iter().filter(named).map(|item| &item.value).collect()
                }
                Expr::List(list) => list.elts.iter().collect(),
                Expr::Tuple(list) => list.elts.iter().collect(),
                _ => Vec::new(),
            };
            found.extend(items.into_iter().map(|item| (item, scope)));
        }
        found
    }

    /// The values `name` is given, by the nearest function around that has
    /// it, else by the file, else by the file it is imported from.
    fn named(&self, name: &str, scope: Scope) -> Vec<(&'a Expr, Scope)> {
        for frames in (1..=scope.frames).rev() {
            let frame = &self.frames[frames - 1];
            if frame.other.contains(name) {
                return Vec::new();
            }
            if let Some(values) = frame.values.get(name) {
                return values.iter().map(|value| (*value, Scope { frames, ..scope })).collect();
            }
        }
        let (mut file, mut name) = (scope.file, name);
        for _ in 0..DEEPEST {
            let Some(here) = self.files.get(file) else { break };
            if here.names.other.contains(name) {
                break;
            }
            if let Some(values) = here.names.values.get(name) {
                return values.iter().map(|value| (*value, Scope { file, frames: 0 })).collect();
            }
            let Some((other, there)) = here.imports.get(name) else { break };
            (file, name) = (*other, there);
        }
        Vec::new()
    }

    /// What `expr` starts with, or ends with.
    fn edge(&self, expr: &'a Expr, scope: Scope, start: bool, depth: usize) -> Edge {
        let mut worst = Edge::Space;
        let values = self.values(expr, scope, depth);
        if values.is_empty() {
            return Edge::Letter;
        }
        for (expr, scope) in values {
            let edge = match expr {
                Expr::StringLiteral(string) => Edge::of(string.value.to_str(), start),
                Expr::BinOp(ast::ExprBinOp { left, right, op: ast::Operator::Add, .. }) => {
                    let (near, far) = if start { (left, right) } else { (right, left) };
                    match self.edge(near, scope, start, depth + 1) {
                        Edge::Nothing => self.edge(far, scope, start, depth + 1),
                        edge => edge,
                    }
                }
                _ => Edge::Letter,
            };
            match edge {
                Edge::Letter => return Edge::Letter,
                Edge::Nothing => worst = Edge::Nothing,
                Edge::Space => {}
            }
        }
        worst
    }

    fn piece(&self, file: usize, part: &'a ast::StringLiteral) -> Piece<'a> {
        let range = part.content_range();
        let exact = self.files[file].text.get(range.start().to_usize()..range.end().to_usize()) == Some(&*part.value);
        Piece { text: &part.value, at: if exact { range.start() } else { part.start() }.to_usize(), exact }
    }

    fn f_string(&mut self, string: &'a ast::ExprFString, scope: Scope, joined: Joined, depth: usize) {
        let mut parts: Vec<Part> = Vec::new();
        let text = |parts: &mut Vec<Part<'a>>, piece: Piece<'a>| match parts.last_mut() {
            Some(Part::Text(pieces)) => pieces.push(piece),
            _ => parts.push(Part::Text(vec![piece])),
        };
        for part in string.value.iter() {
            match part {
                ast::FStringPartRef::Literal(literal) => text(&mut parts, self.piece(scope.file, literal)),
                ast::FStringPartRef::FString(string) => {
                    for element in &string.elements {
                        match element {
                            ast::InterpolatedStringElement::Interpolation(hole) => parts.push(Part::Hole(hole)),
                            ast::InterpolatedStringElement::Literal(literal) => {
                                let (from, to) = (literal.start().to_usize(), literal.end().to_usize());
                                let exact = self.files[scope.file].text.get(from..to) == Some(&*literal.value);
                                let at = if exact { from } else { string.start().to_usize() };
                                text(&mut parts, Piece { text: &literal.value, at, exact });
                            }
                        }
                    }
                }
            }
        }
        let edges: Vec<[Edge; 2]> = parts
            .iter()
            .map(|part| match part {
                Part::Text(pieces) => {
                    let whole: String = pieces.iter().map(|piece| piece.text).collect();
                    [true, false].map(|start| Edge::of(&whole, start))
                }
                Part::Hole(hole) if hole.format_spec.is_none() => {
                    [true, false].map(|start| self.edge(&hole.expression, scope, start, depth))
                }
                Part::Hole(_) => [Edge::Letter; 2],
            })
            .collect();
        let count = parts.len();
        for (i, part) in parts.into_iter().enumerate() {
            let joined = Joined {
                start: edges[..i].iter().fold(joined.start, |outside, [_, end]| end.joins(outside)),
                end: edges[i + 1..count].iter().rev().fold(joined.end, |outside, [start, _]| start.joins(outside)),
            };
            match part {
                Part::Text(pieces) => self.names(scope.file, pieces, joined),
                Part::Hole(hole) if hole.format_spec.is_none() => self.read(&hole.expression, scope, joined, depth + 1),
                Part::Hole(_) => {}
            }
        }
    }

    /// The names in a string, which `pieces` make up.
    fn names(&mut self, file: usize, pieces: Vec<Piece>, joined: Joined) {
        let whole: String = pieces.iter().map(|piece| piece.text).collect();
        let mut from = 0;
        for name in whole.split(char::is_whitespace) {
            let (start, end) = (from, from + name.len());
            from = end + whole[end..].chars().next().map_or(0, char::len_utf8);
            if name.is_empty() || (joined.start && start == 0) || (joined.end && end == whole.len()) {
                continue;
            }
            let mut before = 0;
            for piece in &pieces {
                if start < before + piece.text.len() {
                    let here = piece.exact && end <= before + piece.text.len();
                    let at = if here { piece.at + start - before } else { piece.at };
                    let len = here.then_some(name.len() as u32);
                    self.found.classes[file].push(Word { at: at as u32, len, name: name.to_string() });
                    break;
                }
                before += piece.text.len();
            }
        }
    }

    fn inside(&mut self, frame: Frame<'a>, look: impl FnOnce(&mut Self)) {
        self.frames.push(frame);
        look(self);
        self.frames.pop();
    }

    /// Whether `expr` is one of spidder's elements, and not a name of the file's.
    fn is_element(&self, expr: &Expr) -> bool {
        let Expr::Name(name) = expr else { return false };
        let name = name.id.as_str();
        let file = &self.files[self.file];
        let mut frames = self.frames.iter().chain([&file.names]);
        ELEMENTS.contains(&name)
            && !frames.any(|frame| frame.other.contains(name) || frame.values.contains_key(name))
            && !file.imports.contains_key(name)
    }
}

fn gives_classes(name: &str) -> bool {
    matches!(name, "className" | "class_name")
}

impl<'a> Visitor<'a> for Reader<'a, '_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        let Stmt::FunctionDef(function) = stmt else { return visitor::walk_stmt(self, stmt) };
        // `def Card(class_name="rounded-xl")`, read outside it.
        for parameter in function.parameters.iter_non_variadic_params() {
            if let Some(default) = &parameter.default {
                if gives_classes(parameter.name().as_str()) {
                    self.given(default);
                }
                self.visit_expr(default);
            }
        }
        let mut frame = Frame::of(&function.body);
        frame.takes(&function.parameters);
        self.inside(frame, |reader| reader.visit_body(&function.body));
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        let loops = match expr {
            Expr::Call(call) => {
                match &*call.func {
                    Expr::Subscript(classes) if self.is_element(&classes.value) => self.given(&classes.slice),
                    Expr::Name(name) if name.id == "merge_classes" => self.given(expr),
                    _ => {}
                }
                let element = match &*call.func {
                    Expr::Subscript(classes) => self.is_element(&classes.value),
                    called => self.is_element(called),
                };
                for keyword in &call.arguments.keywords {
                    // A component's `style=` can be anything.
                    if element && keyword.arg.as_ref().is_some_and(|name| name == "style") {
                        self.styled(&keyword.value);
                    }
                    if keyword.arg.as_ref().is_some_and(|name| gives_classes(name.as_str())) {
                        self.given(&keyword.value);
                    }
                }
                return visitor::walk_expr(self, expr);
            }
            Expr::Lambda(lambda) => {
                let mut frame = Frame::default();
                if let Some(parameters) = &lambda.parameters {
                    frame.takes(parameters);
                }
                return self.inside(frame, |reader| visitor::walk_expr(reader, expr));
            }
            Expr::ListComp(made) => &made.generators[..],
            Expr::SetComp(made) => &made.generators[..],
            Expr::DictComp(made) => &made.generators[..],
            Expr::Generator(made) => &made.generators[..],
            _ => return visitor::walk_expr(self, expr),
        };
        let mut frame = Frame::default();
        loops.iter().for_each(|each| frame.visit_expr(&each.target));
        self.inside(frame, |reader| visitor::walk_expr(reader, expr));
    }
}

#[cfg(test)]
mod tests;
