//! Compile errors, reported in Python terms.
//!
//! Every error carries a byte offset into the original `.py` source so the
//! caller can resolve a line and column. A compiler for Python developers that
//! reports WASM addresses is unusable, so offsets are mandatory, not optional.

use ruff_text_size::TextSize;

/// A compile error with a source location.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{kind}")]
pub struct CompileError {
    pub kind: ErrorKind,
    /// Byte offset into the source where the problem starts.
    pub offset: TextSize,
    /// What to write in place of the name at `offset`, when it looks like
    /// a misspelling of one that would work: `count` for `coutn`.
    pub suggestion: Option<String>,
}

impl CompileError {
    pub fn new(kind: ErrorKind, offset: TextSize) -> Self {
        Self { kind, offset, suggestion: None }
    }

    /// This error, suggesting `suggestion` in place of the name it is at.
    pub fn suggest(mut self, suggestion: Option<String>) -> Self {
        self.suggestion = suggestion;
        self
    }

    /// Resolve this error to a 1-based line and column in `source`. The
    /// column counts characters, not bytes, so it is right after an `é`.
    pub fn line_col(&self, source: &str) -> (usize, usize) {
        line_col(source, usize::from(self.offset))
    }

    /// What kind of error this is, as a name that stays the same when the
    /// message is reworded: `unknown-name` for `ErrorKind::UnknownName`.
    pub fn code(&self) -> String {
        let debug = format!("{:?}", self.kind);
        let variant = debug.split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or_default();
        let mut code = String::new();
        for c in variant.chars() {
            if c.is_ascii_uppercase() && !code.is_empty() {
                code.push('-');
            }
            code.push(c.to_ascii_lowercase());
        }
        code
    }

    /// Render a human-readable report with the offending line underlined.
    pub fn report(&self, source: &str, filename: &str) -> String {
        let (line, column) = self.line_col(source);
        let text = source.lines().nth(line - 1).unwrap_or("");
        let gutter = format!("{line}");
        let pad = " ".repeat(gutter.len());
        let mut report = format!(
            "error: {kind}\n  --> {filename}:{line}:{column}\n{pad} |\n{gutter} | {text}\n{pad} | {caret}^",
            kind = plain(&self.kind.to_string()),
            caret = " ".repeat(column.saturating_sub(1)),
        );
        if let Some(suggestion) = &self.suggestion {
            report.push_str(&format!("\n{pad} = help: did you mean `{}`?", plain(suggestion)));
        }
        report
    }
}

/// `text` as it is safe to print. A message can hold a name that isn't the
/// developer's own: a field in the file `spidder api` makes comes from the
/// backend's description. A character that moves the cursor, renames the
/// window or turns the line around is written as its number, `\u{1b}`. No
/// message has a line break of its own.
pub fn plain(text: &str) -> String {
    let acts = |c: char| {
        c.is_control()
            || matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
    };
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if acts(c) { out.extend(c.escape_unicode()) } else { out.push(c) }
    }
    out
}

/// The candidate `name` is most likely a misspelling of, if one is close
/// enough: `count` for `coutn`, `button` for `buton`, `Counter` for
/// `Countr`. Close is a few letters left out, added, changed or swapped
/// (one for a name of up to 5 letters, two up to 8, then three), or only a
/// difference of case. Of equally close candidates, the first is taken.
pub fn closest<'c>(name: &str, candidates: impl IntoIterator<Item = &'c str>) -> Option<String> {
    let length = name.chars().count();
    let limit = if length < 3 { 0 } else { (length / 3).max(1) };
    let wanted: Vec<char> = name.to_lowercase().chars().collect();
    let mut best: Option<(usize, &str)> = None;
    for candidate in candidates {
        if candidate == name || candidate.is_empty() {
            continue;
        }
        let other: Vec<char> = candidate.to_lowercase().chars().collect();
        // Cheap first: lengths too far apart cannot be close.
        if wanted.len().abs_diff(other.len()) > limit {
            continue;
        }
        let distance = edits(&wanted, &other);
        if distance <= limit && best.is_none_or(|(least, _)| distance < least) {
            best = Some((distance, candidate));
        }
    }
    best.map(|(_, candidate)| candidate.to_string())
}

/// The first few of `names`, and how many more there are: `Icon, Card and
/// 60 more`. The whole of a long list hides the line it belongs to.
pub fn a_few(names: &[&str]) -> String {
    const SHOWN: usize = 12;
    // "and 1 more" would be no shorter than the name.
    if names.len() <= SHOWN + 1 {
        return names.join(", ");
    }
    format!("{} and {} more", names[..SHOWN].join(", "), names.len() - SHOWN)
}

/// How many letters to leave out, add, change or swap with the next to
/// turn `a` into `b` (the optimal string alignment distance).
fn edits(a: &[char], b: &[char]) -> usize {
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in rows[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let change = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (rows[i - 1][j] + 1).min(rows[i][j - 1] + 1).min(rows[i - 1][j - 1] + change);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
        }
    }
    rows[a.len()][b.len()]
}

/// The 1-based line and character column of byte `offset` in `source`.
pub fn line_col(source: &str, offset: usize) -> (usize, usize) {
    let mut offset = offset.min(source.len());
    while !source.is_char_boundary(offset) {
        offset -= 1;
    }
    let consumed = &source[..offset];
    let line = consumed.matches('\n').count() + 1;
    let line_start = consumed.rfind('\n').map_or(0, |index| index + 1);
    (line, consumed[line_start..].chars().count() + 1)
}

/// What went wrong.
///
/// Each variant names the Python construct involved and, where useful, the
/// supported alternative — the message is the developer's whole experience of
/// the error.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ErrorKind {
    #[error("could not parse Python: {0}")]
    Syntax(String),

    #[error("`@component` must decorate a function, found a {found}")]
    ComponentNotFunction { found: &'static str },

    #[error("component `{name}` must end with a `return`, returning its view")]
    MissingReturn { name: String },

    #[error("unsupported element `{tag}`{supported}")]
    /// `supported` is ` (supported: ...)`, or empty beside a suggestion.
    UnknownElement { tag: String, supported: String },

    #[error("unsupported expression: {found}")]
    UnsupportedExpr { found: &'static str },

    #[error("`{name}` takes no keyword argument `{keyword}`{takes}")]
    CallKeyword { name: String, keyword: String, takes: String },

    #[error("`{what}()` changes the value and gives `None`: call it on a line of its own")]
    ChangeGivesNone { what: String },

    #[error("`{name}` is not an attribute spidder knows for `{tag}(...)`: write `aria_...` or `data_...` for others, or name the attribute in an issue")]
    UnknownAttribute { name: String, tag: String },

    #[error("`{tag}` holds no children: it is a void element, so give it attributes only, as in `{tag}({example})`")]
    VoidChildren { tag: String, example: &'static str },

    #[error("`{name}` says what a video or an audio is doing, so it belongs on `video(...)` or `audio(...)`, not on `{tag}(...)`")]
    MediaPropOnElement { name: String, tag: String },

    #[error(
        "`autoplay` and `paused` both say whether it plays, and `autoplay` would win once it loads. \
         Keep `paused`, which state can change: `paused=not playing`, with `playing` starting as \
         `True` to play at once"
    )]
    AutoplayAndPaused,

    #[error("`state()` takes exactly one initial value, found {found}")]
    StateArity { found: usize },

    #[error(
        "`state()` must be unpacked into a value and a setter, \
         e.g. `count, set_count = state(0)`"
    )]
    StateBinding,

    #[error(
        "`saved_state()` takes the name to keep the value under, then the value to start \
         with: `name, set_name = saved_state(\"name\", \"\")`"
    )]
    SavedStateArgs,

    #[error(
        "`saved_state()` must be unpacked into a value and a setter, \
         e.g. `name, set_name = saved_state(\"name\", \"\")`"
    )]
    SavedStateBinding,

    #[error(
        "the name `saved_state()` keeps a value under is written out, in quotes: \
         `saved_state(\"notes\", {{}})`. To keep a value for each of several things, keep one \
         dict of them: `set_notes({{**notes, id: text}})`"
    )]
    SavedStateName,

    /// `found` is "a set" or "a tuple".
    #[error(
        "`saved_state()` can't keep {found}: a browser keeps text, numbers, True and False, \
         None, and lists and dicts of them. Keep a list, and make what you need from it"
    )]
    SavedStateKind { found: &'static str },

    /// `place` is "component", or "function" in a helper or test.
    #[error("`{name}` is not defined in this {place}")]
    UnknownName { name: String, place: &'static str },

    #[error(
        "`{name}` is a function: call it here (`{name}(...)`). To hand it on, \
         pass a lambda, or keep it in a dict, `{{\"format\": {name}}}`, and call \
         that: `column[\"format\"](value)`"
    )]
    HelperAsValue { name: String },

    #[error(
        "a function kept in a dict takes its values in order: `column[\"format\"](value)`, \
         without names (`digits=2`), `*` or `**`"
    )]
    HeldCallArguments,

    #[error("a helper function cannot contain {found}")]
    HelperStatement { found: &'static str },

    #[error(
        "`{what}` changes `{target}`, which this function did not make: Python \
         would change the caller's value too, and spidder never changes a live \
         value in place. Change a copy: `{copy}`"
    )]
    ChangeOutside { what: String, target: String, copy: String },

    #[error("`{method}()` is not something a {kind} this function made can do here (it can: {supported})")]
    UnsupportedChange { method: String, kind: &'static str, supported: &'static str },

    #[error(
        "`{name}` is shared state, which only a component reads or sets, so \
         what shows it updates. Pass the value in from a component, \
         `total(cart)`, and set it in the component's handler"
    )]
    SharedOutsideComponent { name: String },

    #[error(
        "`{setter}()` sets shared state, and only a component sets state: a function \
         outside any component can't, since its change would not reach what shows it. \
         Set it in a component's handler, `on_click=lambda: {setter}(...)`, or in a \
         `def` inside the component"
    )]
    SharedSetOutsideComponent { setter: String },

    #[error(
        "`{name}()` is a function outside the component: it can work out a value, but \
         it can't set state, so a handler's lambda can't call it alone. Set the state with \
         its setter, `on_click=lambda: set_x(...)`, or move `{name}` into the component as \
         a `def`, where it can set state, shared state too"
    )]
    HelperAsAction { name: String },

    /// `function` is `theme` or `theme_choice`; `when` says when it changes,
    /// and `example` reads it in a component.
    #[error(
        "`{name}` is worked out once, as the page loads, so it would not follow \
         `{function}()` when {when}. Read `{function}()` in the \
         component: `{example}` in its body updates"
    )]
    ThemeAtTop { name: String, function: &'static str, when: &'static str, example: &'static str },

    #[error("`{function}()` {problem}")]
    FunctionArgument { function: &'static str, problem: &'static str },

    #[error("a class {problem}")]
    RecordClass { problem: String },

    #[error("{problem}")]
    ClassUse { problem: String },

    #[error("{problem}")]
    Partial { problem: String },

    #[error(
        "`{what}` changes `{target}`, an object this function did not make: Python \
         would change the caller's object too, and spidder never changes a live \
         value in place. {fix}"
    )]
    ObjectChange { what: String, target: String, fix: String },

    #[error("`@js` {problem}")]
    JsDecorator { problem: &'static str },

    #[error(
        "`{module}` is a package name, which needs a bundler. Use a file beside \
         this one (`./chart.js`) or a URL, such as \
         `https://cdn.jsdelivr.net/npm/{module}/+esm`"
    )]
    JsPackage { module: String },

    /// `fix` is the JavaScript to write, and the `@js` that names it.
    #[error("`{module}` is the browser's, not a module: {fix}")]
    JsBrowserObject { module: String, fix: String },

    #[error("`{module}` {problem}")]
    JsFile { module: String, problem: String },

    #[error(
        "`{name}` doesn't say what it returns, so its result can't be used: what JavaScript \
         returns may be nothing Python can read (a Promise shows as `{{}}`). Add the return type \
         it has (`-> bool`, `-> str`), or call it on a line of its own"
    )]
    JsResultUnknown { name: String },

    #[error(
        "`use=` takes a lambda of one name, the element, that calls JavaScript: \
         `use=lambda el: draw_chart(el, points)`"
    )]
    UseValue,

    #[error("`{name}` is not an error spidder knows. It can raise and catch: {supported}")]
    UnknownError { name: String, supported: String },

    #[error("a top-level `{found}` is not supported: write `NAME = value`")]
    TopLevelAssign { found: &'static str },

    #[error("{found} at the top of a file is never run: only `NAME = value`, `def`, `class` and imports are. {fix}")]
    TopLevelStatement { found: String, fix: String },

    #[error("`{what}` changes `{name}`, a constant of the file, in place, and a component's body only works out values: {fix}")]
    ConstantChanged { what: String, name: String, fix: String },

    #[error("`{name}` is used before it is defined: move it below `{name} = ...`")]
    UsedBeforeDefined { name: String },

    #[error("`{name}()` {problem}")]
    HelperArguments { name: String, problem: String },

    #[error(
        "`{name}` takes the function to run when it happens: a `def` of the \
         component's, `{name}=save`; a lambda that calls a state setter, a \
         callback prop or a function of the component's, \
         `{name}=lambda: set_count(count + 1)`; or a setter, where the event \
         gives a value (`on_input`, `on_change`): `on_input=set_text`. To do \
         more than one thing, write a `def` and pass it"
    )]
    UnsupportedHandler { name: String },

    #[error(
        "`{name}={callee}({args})` calls `{callee}` once, while the page is being \
         built, not when the event happens. {fix}"
    )]
    HandlerCalled { name: String, callee: String, args: &'static str, fix: String },

    #[error("`{setter}` is not a state setter or callback prop of this component")]
    UnknownSetter { setter: String },

    #[error(
        "`{name}` does not give a value, so its lambda takes no parameter: \
         `{name}=lambda: ...`. A value comes with `on_input` and `on_change` (what \
         was typed or picked), `on_keydown` and `on_keyup` (the key) and \
         `on_drop` (the files dropped){more}"
    )]
    HandlerParams { name: String, more: &'static str },

    #[error("`{name}` takes at most one parameter, which receives the event's value")]
    HandlerTooManyParams { name: String },

    #[error(
        "`{name}` does not give a value, so `{function}` takes no parameter: \
         `def {function}():`. A value comes with `on_input` and `on_change` (what \
         was typed or picked), `on_keydown` and `on_keyup` (the key) and \
         `on_drop` (the files dropped){more}"
    )]
    DefHandlerParams { name: String, function: String, more: &'static str },

    #[error("`{name}` gives one value, so `{function}` takes at most one parameter, which receives it")]
    DefHandlerTooManyParams { name: String, function: String },

    #[error(
        "`on_{event}` listens for `{event}`, which is not an event the browser fires, \
         so its handler would never run"
    )]
    UnknownEvent { event: String },

    #[error(
        "`{name}` gives what was typed or picked, so it belongs on an `input`, \
         `textarea` or `select`, not on `{tag}`"
    )]
    ValueEventOnElement { name: String, tag: String },

    #[error("statement not supported in a component body: {found}")]
    UnsupportedStatement { found: &'static str },

    #[error(
        "code after `return` never runs; a component returns its view once, \
         so move this above the `return` or remove it"
    )]
    UnreachableStatement,

    #[error(
        "`fetch()` gives three or four values to unpack: \
         `data, loading, error = fetch(url)` or `data, loading, error, reload = fetch(url)`"
    )]
    FetchBinding,

    #[error("`fetch()` takes one URL, e.g. `fetch(\"/api/users\")` or `fetch(f\"/api/users/{{user_id}}\")`")]
    FetchArguments,

    #[error(
        "`{name}()` gives three to five values to unpack: the function that sends, \
         whether it is sending, the error, and optionally the answer and the \
         progress: `create, creating, error = {name}(url)`"
    )]
    SendBinding { name: String },

    #[error(
        "a file input takes no `value=`: browsers let only the person choose its files. \
         Keep what they pick in state: `on_change=lambda files: set_files(files)`"
    )]
    FileInputValue,

    #[error(
        "`{name}()` takes one URL, e.g. `{name}(\"/api/todos\")`; the body goes to the \
         function it gives: `create({{\"text\": text}})`"
    )]
    SendArguments { name: String },

    #[error(
        "`download()` gives three or four values to unpack: the function that saves the \
         file, whether it is saving, the error, and optionally the saved file's name: \
         `save, saving, error = download(url)`"
    )]
    DownloadBinding,

    #[error(
        "`download()` takes one URL, e.g. `download(\"/api/sales.csv\")`; the file is called \
         what the server says, or what `name=` does"
    )]
    DownloadArguments,

    #[error(
        "`clipboard()` takes nothing and gives three values to unpack: the function that copies, whether it \
         just copied, and the error: `copy, copied, error = clipboard()`, then `copy(\"some text\")` in a handler"
    )]
    ClipboardBinding,

    #[error("`{function}()` does not take `{name}=`; it takes {takes}")]
    RequestKeyword { function: String, name: String, takes: &'static str },

    #[error(
        "`fetch()` does not take `then=`, and needs none: when the answer arrives, \
         its data, loading and error values change and the page follows. To load \
         again after saving, take `reload` from it and pass that on: \
         `data, loading, error, reload = fetch(url)`, then `post(url, then=reload)`"
    )]
    FetchThen,

    #[error("`credentials=` is \"omit\", \"same-origin\" or \"include\"")]
    RequestCredentials,

    #[error("`retries=` is how many more times to try, a whole number from 0 to 10, e.g. `retries=3`")]
    RequestRetries,

    #[error(
        "`stream=` names what the server sends, to show it as it arrives: `stream=\"text\"` for plain text, or \
         `stream=\"jsonl\"` for one JSON value on each line, e.g. `ask, asking, error, answer = post(\"/api/chat\", stream=\"text\")`"
    )]
    RequestStream,

    #[error(
        "`stream=` can't go with a fifth name, the progress of an upload: the browser reports that only for \
         an answer that comes whole. Leave one of them out"
    )]
    StreamProgress,

    #[error(
        "`optimistic=` takes a function that shows the result before the server answers: \
         a setter, a callback prop, or a `def` or lambda with at most one parameter, which \
         receives the body sent, e.g. `optimistic=lambda todo: set_todos(todos + [todo])`"
    )]
    OptimisticExpected,

    #[error(
        "`fetch()` does not take `optimistic=`: it changes nothing on the server. \
         `post`, `put`, `patch` and `delete` take it"
    )]
    FetchOptimistic,

    #[error(
        "`read_text()` gives three values: write \
         `text, reading, error = read_text(file)`, in a component's body"
    )]
    ReadTextBinding,

    #[error(
        "`read_text()` takes one picked file, and `encoding=` as a string: \
         `read_text(files[0])`, `read_text(file, encoding=\"utf-8-sig\")`"
    )]
    ReadTextArguments,

    #[error(
        "`then=` takes a function to run after it succeeds: `reload`, a setter, a callback \
         prop, or a `def` or lambda with at most one parameter, which receives the answer"
    )]
    ThenExpected,

    #[error(
        "`{name}()` takes a lambda with no parameters, or a function of the component's that needs none{seconds}, e.g. `{name}({example}lambda: set_ready(True))` or `{name}({example}tick)`",
        seconds = if matches!(name.as_str(), "every" | "after") { ", after the number of seconds" } else { "" },
        example = if matches!(name.as_str(), "every" | "after") { "1, " } else { "" }
    )]
    LifecycleArguments { name: String },

    #[error("`page_title()` takes the title, a string, and nothing else: `page_title(\"Reports\")`, or `page_title(f\"({{unread}}) Inbox\")` to follow state")]
    PageTitleArguments,

    #[error("`page_title()` goes in the component's body, on a line of its own, not in a handler or helper. It follows the state it reads, so a handler changes the title by setting that state")]
    PageTitleNotInBody,

    #[error("`{name}` is the name of spidder's `{name}()`, so it cannot also be a prop here; rename the prop")]
    ReservedProp { name: String },

    #[error("`.{name}()` is not supported. Supported methods: {supported}")]
    UnsupportedMethod { name: String, supported: String },

    #[error(
        "`{name}` takes {}, found {given}",
        if fewest == most { format!("{fewest} argument(s)") } else { format!("{fewest} to {most} arguments") }
    )]
    CallArguments { name: String, fewest: usize, most: usize, given: usize },

    #[error(
        "unsupported format spec `{spec}` in an f-string. Supported: width and \
         alignment (`>8`), `,` for thousands, precision (`.2`) and the types `d f e % s`, \
         e.g. `{{price:,.2f}}`"
    )]
    FormatSpec { spec: String },

    #[error("no `@component` function found in this file")]
    NoComponent,

    #[error(
        "`{target}.{method}(...)` changes the value in place, so the UI never hears \
         about it. Build a new value and pass it to the setter instead: {hint}"
    )]
    Mutation { target: String, method: String, hint: String },

    #[error(
        "`{what}` changes `{target}` in place, so the UI never hears about it. \
         Build a new value and pass it to the setter instead: {hint}"
    )]
    StateChangedInPlace { what: String, target: String, hint: String },

    #[error(
        "`{target}.{method}(...)` changes the value in place, which a test does only \
         as a line of its own, not in a lambda or an expression. To keep what a \
         callback is called with, make it with `calls()`: `{target} = calls()`, then \
         read `{target}.calls`"
    )]
    MutationInTest { target: String, method: String },

    #[error(
        "`key=` only applies to the element a list comprehension produces, \
         e.g. `[li(t[\"text\"], key=t[\"id\"]) for t in todos]`"
    )]
    KeyOutsideList,

    #[error(
        "a list key must be computed from the row's item alone, so it stays \
         stable while other state changes"
    )]
    KeyReadsState,

    #[error(
        "each row of a list must be a single element or text, found {found}. \
         Wrap it in an element, e.g. `li(...)`"
    )]
    RowRoot { found: &'static str },

    #[error("unsupported comprehension: {found}")]
    ComprehensionShape { found: &'static str },

    #[error("sets join with `|` (`a | b`), not `+`: Python raises TypeError for `+` on sets too")]
    SetPlus,

    #[error("can only concatenate a list to a list, and a tuple to a tuple (Python raises TypeError here too)")]
    MixedConcat,

    #[error("unsupported index: {found}. Use a literal, e.g. `item[\"name\"]` or `items[0]`")]
    UnsupportedIndex { found: &'static str },

    #[error(
        "`{dict}` is a dict, so `{dict}.{key}` raises AttributeError: a dict's keys are read \
         with `{dict}[\"{key}\"]`, or `{dict}.get(\"{key}\")` for one that may be missing"
    )]
    DictAttribute { dict: String, key: String },

    #[error(
        "`{name}()` is not supported: spidder compiles the app's own functions, its own \
         (`state()`, `fetch()`, ...) and the builtins under \"Everyday Python\" in the README"
    )]
    UnsupportedCall { name: String },

    #[error("`{name}()` goes on a line of its own in a component's body, outside any `if` or loop: {fix}")]
    LifecycleNotInBody { name: String, fix: String },

    #[error("`{name}()` goes on a line of the component's body, {place}: {fix}")]
    RequestMisplaced { name: String, place: &'static str, fix: String },

    // --- Components and props ---------------------------------------------

    #[error(
        "`{name}` is imported from `{module}`, but no `{module}` file was compiled with this \
         one. If it's a file of yours, compile the app's main file, which reads the files it \
         imports. If it's a Python package, it can't run in the browser: use it on your server, \
         and get the data here with `fetch()`"
    )]
    UnresolvedImport { name: String, module: String },

    #[error(
        "`{module}` can't run here, since this file is compiled for the browser: use it on your \
         server, and get the data here with `fetch()`"
    )]
    PackageInBrowser { module: String },

    #[error("`{name}` from `{module}` is not supported yet. From `{module}`, spidder compiles {supported}")]
    UnsupportedLibraryName { module: String, name: String, supported: String },

    #[error("call `{name}` by its own name: write `from {module} import {name}`, then `{name}(...)`")]
    LibraryModuleCall { module: String, name: String },

    #[error("`{function}()` {problem}")]
    LibraryCall { function: String, problem: String },

    #[error("`{name}` {problem}")]
    LibraryValue { name: String, problem: String },

    #[error("`{module}` defines no `{name}`{found}")]
    /// `found` is ` (it defines: ...)`, or empty beside a suggestion.
    NoSuchComponent { module: String, name: String, found: String },

    #[error("{problem}")]
    ModuleImport { problem: String },

    #[error("there are two components named `{name}`")]
    DuplicateComponent { name: String },

    #[error("a component cannot be named `{name}`: that name is {taken}")]
    ReservedComponentName { name: String, taken: &'static str },

    #[error("a helper or constant cannot be named `{name}`: that name is {taken}")]
    ReservedName { name: String, taken: &'static str },

    #[error("unsupported component parameter: {found}")]
    UnsupportedParam { found: &'static str },

    #[error(
        "`{name}` is both a prop and a state value in this component; \
         rename one of them"
    )]
    PropShadowed { name: String },

    #[error(
        "`{name}` is already defined in this component, as a setter, a request \
         or a function: give this value its own name"
    )]
    ComputedRedefined { name: String },

    #[error(
        "`{name}` already names something else in this component, and a name \
         can hold only one of them: give this one its own{hint}"
    )]
    NameTaken { name: String, hint: String },

    #[error(
        "`{name}` is state, and the body works out values from it: change it \
         in a handler, with `{setter}(...)`"
    )]
    StateSetInBody { name: String, setter: String },

    #[error(
        "`{written}` makes `{name}` a new local name of this function, which Python can't \
         read before it is set, so it would fail with UnboundLocalError when it runs. {fix}"
    )]
    StateMadeLocal { name: String, written: String, fix: String },

    #[error(
        "this block sets nothing the component reads afterwards: a component's \
         body works out values, so set a name the view can use"
    )]
    BlockSetsNothing,

    #[error(
        "a component returns its view once, at the end: choose in the view \
         instead, `return p(\"Loading...\") if loading else ul(...)`"
    )]
    BlockReturns,

    #[error(
        "`{param}` of `{function}()` takes a handler only when its hint says so: \
         `{param}: Callable[[int], None]`, with the types JavaScript passes it. \
         A setter can be passed without one"
    )]
    JsCallbackHint { function: String, param: String },

    #[error(
        "`{name}` changes state, so it runs from a handler (`on_click={name}`), \
         not while a value is worked out"
    )]
    OwnChangesState { name: String },

    #[error(
        "a component's body works out values, again whenever what they read \
         changes, so it does not change state: do this in a handler, or in a \
         function the component defines, `def save(): ...`"
    )]
    ActionInBody,

    #[error(
        "`{name}` is set on some paths through the block above but not all, so \
         it may not exist here: give it a value before the block, or set it on \
         every path"
    )]
    SetOnSomePaths { name: String },

    #[error(
        "a computed value is assigned to one name, e.g. `total = sum(prices)`; \
         to take values apart, index them: `first = parts[0]`"
    )]
    ComputedTarget,

    #[error(
        "`{name}` is a prop, and a prop keeps its name. Give the computed value \
         its own, e.g. `clean_{name} = {name}.strip()`"
    )]
    ComputedShadowsProp { name: String },

    #[error(
        "`{setter}` needs a value, and `{event}` gives none: write \
         `{event}=lambda: {setter}(...)` with the value"
    )]
    SetterNeedsValue { setter: String, event: String },

    #[error(
        "`sorted()` takes a list, and optionally `key=lambda x: ...` and `reverse=`: \
         this one has {problem}"
    )]
    SortedArgs { problem: &'static str },

    #[error(
        "`modal=True` only works on `dialog(...)`, and only as the literal `True`. \
         To open and close it, show it conditionally: `dialog(..., modal=True) if open else None`"
    )]
    ModalAttr,

    #[error(
        "a `javascript:` address runs code when it is followed, so spidder doesn't write one. \
         To run code when a link is clicked, use `on_click=`"
    )]
    ScriptUrl,

    #[error("`{component}()` has no parameter `{name}` (it takes: {params})")]
    UnknownProp { component: String, name: String, params: String },

    #[error("`{component}()` takes at most {max} positional argument(s), found {found}")]
    TooManyArgs { component: String, max: usize, found: usize },

    #[error("`{component}()` is missing the argument `{name}`")]
    MissingProp { component: String, name: String },

    #[error("`{component}()` got two values for `{name}`")]
    DuplicateProp { component: String, name: String },

    #[error(
        "`{name}` takes a value, not elements. Only a parameter named \
         `children`, or a `*` parameter such as `*children`, can hold elements"
    )]
    ElementsInValueProp { name: String },

    #[error(
        "`{name}` takes `{component}()`'s extra arguments by position, as in \
         Python: write `{component}(..., p(\"a\"), p(\"b\"))`, not `{name}=`"
    )]
    RestByName { component: String, name: String },

    #[error("there are two parameters named `{name}`, which Python rejects{hint}")]
    DuplicateParam { name: String, hint: &'static str },

    #[error(
        "`{tag}[...]` and `className=` both give the classes: keep one, \
         `{tag}[\"flex gap-3\"](...)` or `{tag}(..., className=\"flex gap-3\")`"
    )]
    ClassesTwice { tag: String },

    #[error(
        "`{tag}[...]` takes the classes as one string: `{tag}[\"flex gap-3\"](...)`, \
         or an expression that gives one"
    )]
    ClassesNotOneString { tag: String },

    #[error("`{tag}[...]` gives the classes; call it with the children: `{tag}[\"flex gap-3\"](...)`")]
    ClassesNotCalled { tag: String },

    #[error(
        "components take `className=`, not brackets: `{name}(..., className=\"p-4\")`. \
         The brackets are for elements, `div[\"p-4\"](...)`"
    )]
    ComponentBrackets { name: String },

    #[error(
        "`*` here: pass the list itself, without `*`. `{call}(..., rows)` \
         places each element of `rows`, in order"
    )]
    SpreadChildren { call: String },

    #[error(
        "`{name}` is not a callback prop, so it cannot take a lambda. \
         Name it `on_{name}` or annotate it `Callable`"
    )]
    NotACallback { name: String },

    #[error(
        "callback prop `{name}` takes the function to run: a `def` of the \
         component's, `{name}=save`; a lambda, `{name}=lambda: set_count(count + 1)`; \
         a state setter, `{name}=set_count`; or a callback prop of this component's"
    )]
    CallbackExpected { name: String },

    #[error(
        "callback prop `{name}` takes a lambda, or in a test a `calls()`, \
         which keeps what it is called with: `saved = calls()`, then `{name}=saved`"
    )]
    CallbackExpectedInTest { name: String },

    #[error("callback `{name}` takes {expected} argument(s), found {found}")]
    CallbackArity { name: String, expected: usize, found: usize },

    #[error("callback prop `{name}` can only default to `None`")]
    CallbackDefault { name: String },

    #[error("`{name}` builds elements, so it can only default to `None`")]
    BuilderDefault { name: String },

    #[error(
        "`{name}` builds elements, so it takes a lambda that returns them (or `None`), \
         e.g. `{name}=lambda row: span(row[\"name\"])`, or a prop like it passed on"
    )]
    BuilderExpected { name: String },

    #[error("`{name}` is called with {expected} argument(s), so its lambda takes {expected}, found {found}")]
    BuilderArity { name: String, expected: usize, found: usize },

    #[error(
        "`{name}` builds elements: call it where they go in the view, e.g. \
         `{name}(row) or span(\"-\")`, or test it with `if {name}`"
    )]
    BuilderAsValue { name: String },

    #[error("`{name}(...)` {problem}")]
    BuilderCall { name: String, problem: String },

    #[error("`children` can only default to `None` or `[]`")]
    ChildrenDefault,

    /// `expected` is the parameter with its type hint, e.g. `` `label: str` ``.
    #[error("`{component}()` expects {expected}, found {found}")]
    PropKind { component: String, expected: String, found: &'static str },

    #[error(
        "`{name}` holds elements, so it can only be placed in the view, \
         e.g. `div({name})`"
    )]
    ChildrenAsValue { name: String },

    #[error(
        "`{name}` is a callback, so it can only be called in a handler, passed on, \
         e.g. `on_click=lambda: {name}()`, or tested for being passed: `if {name}:`, \
         `{name} is None`"
    )]
    CallbackAsValue { name: String },

    #[error(
        "`{name}` is a component, so it renders elements: use it in the view, \
         not inside a value"
    )]
    ComponentInValue { name: String },

    #[error(
        "`{name}(...)` makes an element, so it cannot be used as a value here. Put it \
         in the view: as a child, `div({name}(...))`, in a list of children, \
         `ul([li(\"a\"), li(\"b\")])`, or as a branch, `{name}(...) if ok else None`"
    )]
    ElementInValue { name: String },

    #[error(
        "`{name}` cannot be a list row: a row must be exactly one element, \
         but `{name}` does not return a single element"
    )]
    ComponentRowRoot { name: String },

    #[error(
        "`Router()` takes a dict from paths to pages, e.g. \
         `Router({{\"/\": Home, \"/users/<id>\": User}}, not_found=NotFound)`"
    )]
    RouterTable,

    #[error("`Router()` takes the table of pages, `not_found=` and `error=`, nothing else")]
    RouterKeyword,

    #[error("a path in `Router()` is a string starting with `/`, e.g. `\"/about\"` or `\"/users/<id>\"`")]
    RoutePattern,

    #[error("the path `{pattern}` has {problem}")]
    RouteSegment { pattern: String, problem: &'static str },

    #[error(
        "a page in `Router()` is a component, named without calling it: \
         `\"/\": Home`, not {found}"
    )]
    RoutePage { found: String },

    #[error("`{name}` is not a component this file defines or imports, so it cannot be a page")]
    RoutePageUnknown { name: String },

    /// `when` says when `Router()` builds the page, and what it gives it.
    #[error("write `{name}`, not `{name}(...)`: `Router()` builds it {when}")]
    RoutePageCalled { name: String, when: &'static str },

    #[error("`{page}()` has no prop `{name}` for the path's `<{name}>` (its props: {props})")]
    RouteParamNotProp { page: String, name: String, props: String },

    #[error(
        "`<{name}>` is part of the URL, so it is a string, but `{page}()` declares \
         `{name}: {hint}`. Declare it `{name}: str` and convert it inside, e.g. `int({name})`"
    )]
    RouteParamKind { page: String, name: String, hint: String },

    #[error(
        "`{page}()` needs `{name}`, but the path `{pattern}` does not give it. \
         Add `<{name}>` to the path, or give `{name}` a default"
    )]
    RouteMissingProp { page: String, name: String, pattern: String },

    #[error("`{pattern}` and `{other}` match the same paths, so one of them could never show")]
    RouteClash { pattern: String, other: String },

    #[error("the `not_found` page is given no props, but `{page}()` needs `{name}`. Give it a default")]
    NotFoundProps { page: String, name: String },

    /// `fix` renames the parameter to `message`, or gives another a default.
    #[error(
        "the `error` page is given only `message`, the error's text, but `{page}()` \
         needs `{name}`. {fix}"
    )]
    ErrorPageProps { page: String, name: String, fix: String },

    #[error(
        "the `error` page is given `message` as text, such as \"ValueError: ...\", \
         but `{page}()` declares it as {hint}. Declare `message: str`"
    )]
    ErrorPageMessage { page: String, hint: String },

    #[error("`navigate()` takes one path, e.g. `navigate(\"/users/\" + id)`, found {found} arguments")]
    NavigateArity { found: usize },

    #[error(
        "`unique_id()` gives one id: give it one name, `field = unique_id(\"field\")`"
    )]
    UniqueIdTarget,

    #[error(
        "`unique_id()` takes nothing, or a string to start the id with: \
         `unique_id()` gives `sp3`, `unique_id(\"field\")` gives `field-sp3`"
    )]
    UniqueIdArgs,

    #[error(
        "`unique_id()` goes on a line of its own in a component's body, \
         `field = unique_id(\"field\")`, where it runs once for each copy of the \
         component. Then use the name: `input(id=field)`, `f\"{{field}}-error\"`"
    )]
    UniqueIdPlace,

    #[error(
        "`focus()` takes one id, the element's to focus: `focus(field)`, \
         `focus(f\"{{tabs}}-{{index}}\")`"
    )]
    FocusArity,

    #[error(
        "`focus()` moves the keyboard focus when something happens, so it goes \
         in an event handler: `on_keydown=lambda key: focus(next_id) if key == \"ArrowDown\" else None`"
    )]
    FocusPlace,

    /// `call` is the call as written, as far as it can be shown.
    #[error(
        "`{name}()` runs when something happens, so it goes in a handler: \
         `on_click=lambda: {call}`. To run it once the component is on the page, \
         `on_mount(lambda: {call})`"
    )]
    HandlerOnlyCall { name: String, call: String },

    #[error(
        "`title()` is SVG's `<title>` element, which goes in an `svg(...)`. \
         To name the browser's tab, write `page_title({text})`"
    )]
    TitleForTab { text: String },

    #[error(
        "`navigate()` takes only `replace=` and `scroll=` besides the path, each \
         written as `True` or `False`: `navigate(\"?q=\" + text, replace=True)`, \
         `navigate(\"?page=2\", scroll=False)`"
    )]
    NavigateKeyword,

    #[error(
        "`location()` gives the URL's path and its query: unpack it into two names, \
         e.g. `path, query = location()`, and pass it nothing"
    )]
    LocationBinding,

    #[error(
        "`location()` goes on a line of its own in a component's body: \
         `path, query = location()`. The two names follow the URL; the \
         component's handlers and view read them, and a function of yours is \
         given them: `where(path)`"
    )]
    LocationPlace,

    #[error(
        "`spidder.testing` is for test files: name this file `test_*.py` (or \
         `*_test.py`) and run it with `spidder test`"
    )]
    TestingOutsideTestFile,

    #[error(
        "`spidder.server` runs on your server, and this file is compiled for the \
         browser: import it in the server's own file, and get the data here with \
         `fetch()`"
    )]
    ServerInBrowser,

    #[error("`spidder.testing` has no `{name}`. It has: {supported}")]
    UnknownTestingName { name: String, supported: String },

    #[error(
        "`{name}` waits for the page, so it works in a test (`def test_...():`) \
         or a function in a test file, not here"
    )]
    TestingOutsideTest { name: String },

    #[error("`{name}` {problem}")]
    TestingArguments { name: String, problem: String },

    #[error(
        "`{name}` waits for the page, which it cannot do inside {inside}: use a \
         `for` loop, or a list comprehension"
    )]
    TestWaitsInside { name: String, inside: &'static str },

    #[error("a test {problem}")]
    TestFunction { problem: &'static str },
}

#[cfg(test)]
mod suggestion_tests {
    use super::closest;

    #[test]
    fn a_misspelling_finds_the_name_it_is_closest_to() {
        let names = ["count", "set_count", "items", "label"];
        // Swapped, missing, added and changed letters.
        assert_eq!(closest("coutn", names), Some("count".into()));
        assert_eq!(closest("cont", names), Some("count".into()));
        assert_eq!(closest("itemss", names), Some("items".into()));
        assert_eq!(closest("lable", names), Some("label".into()));
        assert_eq!(closest("set_cuont", names), Some("set_count".into()));
        // Case alone.
        assert_eq!(closest("Count", names), Some("count".into()));
    }

    #[test]
    fn nothing_is_suggested_when_nothing_is_close() {
        let names = ["count", "items"];
        assert_eq!(closest("total", names), None);
        // Too short to guess at: `x` is not taken for `y`.
        assert_eq!(closest("x", ["y", "xy"]), None);
        assert_eq!(closest("ab", ["ac"]), None);
        // The name itself is not a suggestion.
        assert_eq!(closest("count", names), None);
        // Five letters allow one edit, not two.
        assert_eq!(closest("cuotn", names), None);
    }

    #[test]
    fn the_closest_wins_then_the_first() {
        assert_eq!(closest("cont", ["contact", "count"]), Some("count".into()));
        assert_eq!(closest("bat", ["cat", "hat"]), Some("cat".into()));
        // Longer names allow more edits: two for six to eight letters.
        assert_eq!(closest("buton", ["button"]), Some("button".into()));
        assert_eq!(closest("hedaer", ["header"]), Some("header".into()));
        assert_eq!(closest("set_itmes", ["set_items"]), Some("set_items".into()));
    }
}
