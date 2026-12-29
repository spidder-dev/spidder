use super::*;

/// What is said about `classes`, with the name that was meant or `-`.
fn said(classes: &str) -> Vec<(String, String)> {
    let names: Vec<&str> = classes.split_whitespace().collect();
    let word = |(at, name): (usize, &&str)| Word { at: at as u32, len: Some(1), name: name.to_string() };
    let warnings = judge(vec![names.iter().enumerate().map(word).collect()]).remove(0);
    let name = |warning: &Warning| names[warning.at as usize].to_string();
    warnings.into_iter().map(|warning| (name(&warning), warning.suggestion.unwrap_or("-".to_string()))).collect()
}

fn check(pairs: &[(&str, &str)]) {
    let names: Vec<&str> = pairs.iter().map(|(name, _)| *name).collect();
    let expected = pairs.iter().map(|(name, meant)| (name.to_string(), meant.to_string()));
    assert_eq!(said(&names.join(" ")), expected.collect::<Vec<_>>());
}

/// The names read from files, each with its line.
fn read(files: &[(&str, &[(String, usize)])]) -> Vec<Vec<(usize, String)>> {
    let sources: Vec<Source> = files.iter().map(|(text, deps)| Source { text, deps, library: false }).collect();
    let line = |text: &str, at: u32| text[..at as usize].matches('\n').count() + 1;
    let found = given(&sources).classes.into_iter().zip(files);
    found
        .map(|(words, (text, _))| {
            for Word { at, len, name } in &words {
                assert!(len.is_none_or(|len| text[*at as usize..].starts_with(name) && len as usize == name.len()));
            }
            words.into_iter().map(|word| (line(text, word.at), word.name)).collect()
        })
        .collect()
}

/// The names in one file, in one string.
fn names(text: &str) -> String {
    let found = read(&[(text, &[])]).remove(0);
    found.into_iter().map(|(_, name)| name).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_slip_is_put_right() {
    check(&[
        ("bg-bleu-500", "bg-blue-500"),
        ("itms-center", "items-center"),
        ("item-center", "items-center"),
        ("text-centre", "text-center"),
        ("flex-coll", "flex-col"),
        ("roundedd-lg", "rounded-lg"),
        ("juistify-between", "justify-between"),
        ("gb-white", "bg-white"),
        ("textlg", "text-lg"),
        ("wf-ull", "w-full"),
        ("flex0col", "flex-col"),
        ("hiden", "hidden"),
        ("tezt-lg", "text-lg"),
        ("bg-grey-500", "bg-gray-500"),
        ("-translte-x-4", "-translate-x-4"),
        ("bg-bleu-500/40", "bg-blue-500/40"),
        ("!bg-bleu-500", "!bg-blue-500"),
        ("bg-bleu-500!", "bg-blue-500!"),
        ("hovr:bg-blue-600", "hover:bg-blue-600"),
        ("dark:hovr:bg-bleu-600", "dark:hover:bg-blue-600"),
        // Tailwind has the variant, and the list doesn't.
        ("data-open:fex-col", "data-open:flex-col"),
        ("group-hover/tip:felx", "group-hover/tip:flex"),
    ]);
}

#[test]
fn only_tailwinds_names_have_a_colon() {
    check(&[("dm:h-12", "-"), ("hover:bg-primary", "-"), ("md:grid-col-3", "-"), ("hover:btn", "-")]);
    let message = |name: &str| {
        let word = Word { at: 0, len: None, name: name.to_string() };
        judge(vec![vec![word]]).remove(0).remove(0).message
    };
    let said = "Tailwind has `h-12`, but not with `dm:` before it, so `dm:h-12` gives no style";
    assert_eq!(message("dm:h-12"), said);
    assert_eq!(message("hover:"), "`hover:` has no class after it, so it gives no style");
    let said = "Tailwind has no class `bg-primary`, so `md:hover:bg-primary` gives no style";
    assert_eq!(message("md:hover:bg-primary"), said);
}

/// Names of the app's own, for a test or a script to find, and names from
/// other libraries.
/// Asking Tailwind starts it, which takes as long as the rest of a small
/// app's build: only names that could be a mistake are worth that.
#[test]
fn a_value_of_the_apps_own_is_not_asked_about() {
    let doubt = |name: &&str| Table::get().doubt(name).is_some();
    let right = "dark:ring-white/[0.14] md:grid-cols-[1fr_20rem] sm:aspect-[4/3] dark:bg-[#0b0b0f]/80 \
                 [&_svg]:size-4 has-[input:focus-visible]:outline-2 group-hover/bar:h-1.5 \
                 group-data-[size=sm]/tabs:p-2 dark:bg-gray-950/98 data-active:p-4 not-data-[side=left]:p-4 \
                 forced-colors:bg-[color:CanvasText] md:[mask-type:alpha] hover:-mt-[3px]! \
                 min-[50rem]:p-(--gap) @md/main:flex";
    let right: Vec<&str> = right.split_whitespace().collect();
    assert_eq!(right.iter().filter(|name| doubt(name)).count(), 0);
    let made = crate::cli::tailwind::with_a_style(right.iter().map(|name| name.to_string()).collect()).unwrap();
    assert_eq!(made.len(), right.len(), "{made:?}");

    let wrong = "dm:p-[3px] md:p-[] md:p-[3px hover:p-4/50 hover:rign-[3px] md:bg-bleu-500/[0.1] md:[mask] \
                 hover/bar:p-4";
    assert_eq!(wrong.split_whitespace().filter(|name| !doubt(name)).collect::<Vec<_>>(), [""; 0]);
}

#[test]
fn other_names_are_no_mistakes() {
    let own = "row status card cards title btn btn-primary text-primary bg-light bg-brand animate-in px4 \
               col-md-6 is-active container-fluid collapsed mark-none clock black fa-10x todo-item nav__link \
               js-menu Header a é 100 -- - group peer group/item peer/email";
    assert_eq!(said(own), []);
}

/// Names that aren't in the list: Tailwind has the last word.
#[test]
fn what_tailwind_makes_is_no_mistake() {
    let names = "p-4 w-84 w-13.25 bg-red-500/33 bg-[#123456] grid-cols-[1fr_auto] [mask-type:luminance] \
                 [&>svg]:size-4 data-[state=open]:flex group-data-open/menu:hidden supports-[display:grid]:grid \
                 min-[900px]:flex bg-(--mine) bg-gradient-to-t break-words rounded text-sm/6 animate-spidder-dots \
                 bg-accent/50 *:p-4 -translate-x-1/2 z-60 @md:size-9 ring-3 md:max-lg:flex pointer-coarse:p-4 \
                 not-hover:opacity-75 in-focus:p-1 nth-3:flex";
    assert_eq!(said(names), []);
}

/// Tailwind makes a style for the names in the list, in every form the list
/// says they have. `tools/tailwind-classes.mjs` asked it about all of them, so
/// this takes one in twenty: enough to notice if the list is read wrongly.
#[test]
fn the_list_is_right() {
    let table = Table::get();
    assert!(table.names().len() > 20_000);
    let mut names: BTreeSet<String> = table.names().into_iter().step_by(20).map(|name| name.text).collect();
    names.extend(table.variants.iter().map(|variant| format!("{}:flex", variant.text)));
    for (start, lines) in table.starts.iter().filter(|(start, _)| !start.is_empty()) {
        for line in lines.iter().map(|line| &table.lines[*line]) {
            names.extend(line.modifiers.last().map(|modifier| format!("{start}-{}/{modifier}", line.ends[0])));
            names.extend(line.whole.then(|| format!("{start}-777")));
            names.extend(line.quarters.then(|| format!("{start}-7.75")));
        }
    }
    assert!(names.iter().all(|name| table.has(name)));
    let made = crate::cli::tailwind::with_a_style(names.clone()).unwrap();
    assert_eq!(names.difference(&made.into_iter().collect()).collect::<Vec<_>>(), Vec::<&String>::new());
}

#[test]
fn classes_are_read_where_they_are_given() {
    let source = r#"
BOX = "a1 a2"
TONES = {"good": "b1", "bad": "b2"}
SIZES = ["c1", "c2"]
UNUSED = "never"

def App(tone, wide, class_name="d1"):
    label = "e1"
    label = "e2"
    return div[f"f1 {BOX} f2"](
        p["g1 " + TONES[tone]]("not-a-class"),
        p[TONES["good"] if wide else SIZES[0]](className="h1"),
        Card(class_name=label, title="not-a-class"),
        a[merge_classes("i1", wide and "i2")](href="not-a-class"),
        b[" ".join(["j1", "j2"])](),
        i[TONES.get(tone, "k1")](),
        row["not-a-class"],
        [li["l1" "l2 " 'l3']() for item in items],
    )
"#;
    let found = names(source);
    let mut found: Vec<&str> = found.split(' ').collect();
    found.sort();
    let expected = "a1 a2 b1 b2 c1 c2 d1 e1 e2 f1 f2 g1 h1 i1 i2 j1 j2 k1 l1l2 l3";
    assert_eq!(found.join(" "), expected);
}

/// A piece of a name is not a name: `lint` warns about those.
#[test]
fn pieces_are_left_out() {
    assert_eq!(names(r#"div[f"a-{x} b c-{y}-d {z}e f"]()"#), "b f");
    assert_eq!(names(r#"div["a b-" + x + " c d"]()"#), "a c d");
    assert_eq!(names(r#"div["a b" + ("-c d" if x else "-e f")]()"#), "a d f");
    assert_eq!(names(r#"div["a b" + (" c" if x else "")]()"#), "a b c");
    assert_eq!(names(r#"div[f"{'a ' if x else ''}b {'c' if x else ''}d"]()"#), "a b");
    assert_eq!(names("BOX = 'a '\ndiv[BOX + 'b']()\ndiv[f'{BOX}c']()"), "a b c");
    assert_eq!(names(r#"div["-".join(["a", "b"])]()"#), "");
}

/// The nearest name counts, as in Python.
#[test]
fn a_name_is_the_nearest_one() {
    let source = "
look = 'a'
def One(look): return p[look]()
def Two():
    look = 'b'
    return p[look](), [p[look]() for look in looks], (lambda look: p[look]())
def Three(): return p[look]()
def Four():
    for look in looks: p[look]()
";
    assert_eq!(names(source), "a b");
    assert_eq!(names("def p(x): ...\np['a']()\ndiv['b']()"), "b");
    // Names that mean each other don't go round for ever.
    assert_eq!(names("a = b\nb = a\np[a]()\nc = c + ' x'\np[c]()"), "x");
}

/// Each step names the one before, which could be any of them.
#[test]
fn a_class_built_up_in_steps_is_read_once() {
    let app = |steps: usize| {
        let step = |i| format!("    look = look + ' a{i}'\n    look = look if x else 'b{i}'\n");
        let steps: String = (0..steps).map(step).collect();
        format!("def App(x):\n    look = 'p-4'\n{steps}    return p[look + ' c' + look]()\n")
    };
    let found = names(&app(10));
    assert_eq!(found.split(' ').count(), 21, "{found}");
    // No code is worth waiting for: it gives up, and says less.
    let started = std::time::Instant::now();
    names(&app(500));
    names(&format!("T = T['a'] if x else T['b']\n{}p[T['c'] + T['d']]()", "T = T[x]\n".repeat(500)));
    assert!(started.elapsed().as_secs() < 5);
}

#[test]
fn a_name_is_followed_to_the_file_it_is_in() {
    let deps = [("looks".to_string(), 1)];
    let app = ("from looks import BOX as box, Card\np[box + ' b']()", &deps[..]);
    let looks = ("Card = 'never'\nBOX = 'a'\n", &[][..]);
    assert_eq!(read(&[app, looks]), [vec![(2, "b".to_string())], vec![(2, "a".to_string())]]);
}

/// A name with an escape in it isn't in the file as it is, so there is
/// nothing to put in its place.
#[test]
fn an_escape_has_no_quick_fix() {
    let source = "div['bg-bl\\x65u-500 itms-center']()\ndiv['''\n  flex-coll\n''']()";
    let found = warnings(&[Source { text: source, deps: &[], library: false }]).remove(0);
    let found: Vec<_> = found.iter().map(|w| (w.at, w.len, w.suggestion.as_deref())).collect();
    let at = source.find("flex-coll").unwrap() as u32;
    assert_eq!(found, [(4, None, None), (4, None, None), (at, Some(9), Some("flex-col"))]);
}

#[test]
fn a_name_in_a_message_is_safe_to_print() {
    let source = "div['x:\\x1b]0;title']()";
    let found = warnings(&[Source { text: source, deps: &[], library: false }]).remove(0);
    assert_eq!(found.len(), 1);
    let shown = found[0].report(source, "app.py");
    assert!(!shown.contains(char::is_control), "{shown:?}");
}
