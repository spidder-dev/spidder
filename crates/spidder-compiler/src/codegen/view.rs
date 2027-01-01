//! Views: DOM construction for elements, text, conditionals, keyed lists
//! and component calls, plus one effect per value that can change.

use super::*;

/// Elements created in the SVG namespace.
pub(super) const SVG_TAGS: &[&str] = &[
    "svg", "path", "circle", "g", "rect", "line", "polyline", "polygon", "ellipse", "text", "tspan",
    "title", "defs", "linear_gradient", "radial_gradient", "stop", "clip_path", "use", "image",
    "symbol", "mask", "pattern", "marker", "text_path", "foreign_object", "filter_",
    "fe_gaussian_blur", "fe_offset", "fe_blend", "fe_color_matrix", "fe_composite", "fe_drop_shadow",
    "fe_flood", "fe_merge", "fe_merge_node", "fe_morphology", "fe_turbulence", "fe_displacement_map",
];

/// The DOM's name for an element. A trailing `_` is there only because the word is Python's
/// (`del_`, `map_`, `filter_`), and SVG's names are camel case where Python's take `_`
/// (`linear_gradient` is `linearGradient`, `fe_drop_shadow` is `feDropShadow`).
fn dom_tag(tag: &str) -> String {
    let mut words = tag.trim_end_matches('_').split('_');
    let mut name = words.next().unwrap_or_default().to_string();
    for word in words {
        let mut letters = word.chars();
        if let Some(first) = letters.next() {
            name.extend(first.to_uppercase());
            name.push_str(letters.as_str());
        }
    }
    name
}

/// Elements whose keys do something of their own (typing, clicking), so a
/// keydown handler on them leaves the browser's behaviour alone.
pub(super) const NATIVE_KEYS: &[&str] = &["input", "textarea", "select", "button", "a"];

/// Emit construction code for one node, returning the JS variable holding it.
pub(super) fn emit_node(node: &Node, out: &mut String, counter: &mut Counter) -> String {
    match node {
        Node::Element { at, tag, class_name, attrs, handlers, uses, children } => {
            let var = next_var(counter, "el");
            out.push_str(&crate::sourcemap::marker(*at));
            let svg = SVG_TAGS.contains(&tag.as_str());
            if svg {
                let made = format!("document.createElementNS(\"http://www.w3.org/2000/svg\", {})", js_string(&dom_tag(tag)));
                out.push_str(&format!("  const {var} = {};\n", counter.placed(made, *at)));
            } else {
                let made = format!("document.createElement({})", js_string(&dom_tag(tag)));
                out.push_str(&format!("  const {var} = {};\n", counter.placed(made, *at)));
            }

            match class_name {
                // An SVG element's `className` is read-only.
                Some(Expr::Str(classes)) if svg => out.push_str(&format!(
                    "  {var}.setAttribute(\"class\", {classes});\n",
                    classes = js_string(classes),
                )),
                Some(Expr::Str(classes)) => out.push_str(&format!(
                    "  {var}.className = {classes};\n",
                    classes = js_string(classes),
                )),
                Some(classes) => emit_attr(&var, "class", classes, out),
                None => {}
            }
            // A select can only show a value once its options exist, so its
            // `value` is written after the children are appended.
            // A video or an audio is played, sought and turned up once its
            // sources are in, likewise (see `MEDIA_PROPS`).
            let after_children =
                |name: &str| (tag == "select" && name == "value") || crate::analyse::MEDIA_PROPS.contains(&name);
            let mut ordered: Vec<&(String, Expr)> = attrs.iter().filter(|(name, _)| !after_children(name)).collect();
            // A range keeps its value within its bounds as each is written:
            // `value=250` written before `min=100, max=500` is clamped to the
            // default 0..100 first, and stays wrong. So `value` is written
            // after `type`, `min`, `max` and `step`.
            let bound = |name: &str| matches!(name, "type" | "min" | "max" | "step");
            if let Some(at) = ordered.iter().position(|(name, _)| name == "value")
                && let Some(last) = ordered.iter().rposition(|(name, _)| bound(name))
                && last > at
            {
                let value = ordered.remove(at);
                ordered.insert(last, value);
            }
            for (name, value) in ordered {
                match (name.as_str(), value) {
                    // Shown with `showModal()` once on the page: Escape,
                    // focus kept inside, the rest of the page inert.
                    ("modal", _) => out.push_str(&format!("  __rt.modal({var});\n")),
                    // The attribute only works on page load; an element
                    // that appears later is focused by the runtime.
                    ("autofocus", Expr::Bool(true)) => {
                        emit_attr(&var, name, value, out);
                        out.push_str(&format!("  __rt.focusSoon({var});\n"));
                    }
                    // An address at `/...` is within the app, which may be
                    // served from a sub-folder (`--base`): a link's, an
                    // image's or a video's, a poster's or a quote's source.
                    (_, _) if crate::analyse::is_url_attr(tag, name) && within_app(value) => {
                        emit_url_attr(&var, name, value, out)
                    }
                    // Each address in a responsive image's list, likewise.
                    ("srcset", Expr::Str(list)) if list.split(',').any(|entry| entry.trim_start().starts_with('/')) => {
                        out.push_str(&format!("  {var}.setAttribute(\"srcset\", {});\n", srcset_js(list)));
                    }
                    // The word `true` or `false`, which leaving it off is not.
                    (_, Expr::Bool(on)) if crate::analyse::ENUMERATED_ATTRS.contains(&name.as_str()) => {
                        out.push_str(&format!("  {var}.setAttribute({}, \"{on}\");\n", js_string(name)));
                    }
                    (_, value) if crate::analyse::ENUMERATED_ATTRS.contains(&name.as_str()) && value.is_dynamic() => {
                        out.push_str(&format!(
                            "  __rt.effect(() => __rt.attr({var}, {}, __rt.truthy({}) ? \"true\" : \"false\"));\n",
                            js_string(name),
                            js(value),
                        ));
                    }
                    // Whether a video or audio plays without sound is a
                    // property: the attribute only sets how it starts.
                    ("muted", Expr::Bool(on)) => {
                        emit_attr(&var, name, value, out);
                        if *on {
                            out.push_str(&format!("  {var}.muted = true;\n"));
                        }
                    }
                    ("muted", value) if value.is_dynamic() => {
                        out.push_str(&format!("  __rt.effect(() => {{ {var}.muted = __rt.truthy({}); }});\n", js(value)));
                    }
                    _ => emit_attr(&var, name, value, out),
                }
            }
            // A place files can be dropped (see `__rt.dropZone`).
            if handlers.iter().any(|handler| handler.event == "drop") {
                out.push_str(&format!("  __rt.dropZone({var});\n"));
            }
            for handler in handlers {
                // One listener per event. It runs the setter, which notifies
                // only the effects subscribed to that signal. The event object
                // itself is never passed on: a handler that takes a parameter
                // receives the event's value instead (`__rt.value`). A file
                // input's is the files picked, from a helper of its own, so
                // only an app with one ships what files need.
                let file_input = tag == "input"
                    && attrs.iter().any(|(name, value)| name == "type" && matches!(value, Expr::Str(s) if s == "file"));
                // Only the events that carry them give the files, or a
                // media element's time: a key pressed on either is a key.
                // A scroll gives how far the element is scrolled.
                let file_input = file_input && matches!(handler.event.as_str(), "change" | "input");
                let media = matches!(tag.as_str(), "video" | "audio")
                    && crate::analyse::MEDIA_VALUE_EVENTS.contains(&handler.event.as_str());
                let value = if handler.event == "drop" {
                    "__rt.dropped(__e)"
                } else if file_input {
                    "__rt.files(__e)"
                } else if media && handler.event == "error" {
                    "__rt.mediaError(__e)"
                } else if media {
                    "__rt.media(__e)"
                } else if tag == "img" && handler.event == "load" {
                    "__rt.imageSize(__e)"
                } else if handler.event == "scroll" {
                    "__rt.scrolled(__e)"
                } else {
                    "__rt.value(__e)"
                };
                // A video's or an audio's files may be its `source`s, and a
                // source that fails sends its error to itself, which doesn't
                // bubble: the media element hears it on the way down, and
                // passes it on once the last source has failed, since the
                // browser tries each in turn.
                let media_error = media && handler.event == "error";
                // A submitted form must not reload the page.
                // Arrow keys and Space on a custom widget (a menu, say) must
                // not scroll the page, nor Enter click the button that gets
                // the focus back; form controls and buttons keep theirs.
                // A dropped file must not be opened in place of the app.
                // Entering and leaving count only at the element's edge,
                // not between its children.
                let prevent = if media_error {
                    "if (!__rt.mediaFailed(__e)) return; "
                } else if handler.event == "submit" || handler.event == "drop" {
                    "__e.preventDefault(); "
                } else if handler.event == "dragenter" || handler.event == "dragleave" {
                    "if (!__rt.dragEdge(__e)) return; "
                } else if handler.event == "keydown" && !NATIVE_KEYS.contains(&tag.as_str()) {
                    "__rt.widgetKeys(__e); "
                } else {
                    ""
                };
                let body = match &handler.callback {
                    Callback::Lambda { params, action, at } => {
                        let action = stop_in(*at, &action_js(action));
                        match params.as_slice() {
                            [param] => format!("{{ {prevent}const {} = {value}; {action}; }}", js_ident(param)),
                            _ if prevent.is_empty() => action,
                            _ => format!("{{ {prevent}{action}; }}"),
                        }
                    }
                    // A callback prop may be None (`on_close=None`), which
                    // means "no handler", as it would for the element.
                    Callback::Forward(name) => {
                        let name = js_ident(name);
                        let arg = if handler.gives_value { value } else { "" };
                        format!("{{ {prevent}if ({name}) {name}({arg}); }}")
                    }
                };
                let param = if body.contains("__e") { "__e" } else { "" };
                out.push_str(&format!(
                    "  {var}.addEventListener({event}, ({param}) => {body}{capture});\n",
                    event = js_string(&handler.event),
                    capture = if media_error { ", true" } else { "" },
                ));
            }

            for child in children {
                let child_var = emit_node(child, out, counter);
                out.push_str(&format!("  {var}.appendChild({child_var});\n"));
            }
            for (name, value) in attrs.iter().filter(|(name, _)| after_children(name)) {
                match media_setter(name) {
                    Some(setter) => emit_media_prop(&var, setter, value, out),
                    None => emit_attr(&var, name, value, out),
                }
            }
            // JavaScript given the element, with its children, once it is
            // on the page (see `__rt.use`).
            for given in uses {
                out.push_str(&crate::sourcemap::marker(given.at));
                out.push_str(&format!(
                    "  __rt.use({var}, ({}) => {});\n",
                    js_ident(&given.param),
                    js(&given.body),
                ));
            }
            var
        }

        Node::Text(expr) => {
            let var = next_var(counter, "txt");
            if expr.is_dynamic() {
                // A dynamic text child gets its own text node and its own
                // effect, so a change rewrites exactly this node.
                out.push_str(&format!("  const {var} = document.createTextNode(\"\");\n"));
                out.push_str(&format!(
                    "  __rt.effect(() => {{ {var}.data = {value}; }});\n",
                    value = display(expr),
                ));
            } else {
                out.push_str(&format!(
                    "  const {var} = document.createTextNode({value});\n",
                    value = static_text(expr),
                ));
            }
            var
        }

        Node::Show { test, then, otherwise, .. } => {
            let var = next_var(counter, "show");
            let then_js = closure("", then.as_deref(), counter);
            let else_js = closure("", otherwise.as_deref(), counter);
            out.push_str(&format!(
                "  const {var} = __rt.when(() => {test}, {then_js}, {else_js});\n",
                test = js(test),
            ));
            var
        }

        Node::Each { source, var: item, unpack, key, row, .. } => {
            let var = next_var(counter, "list");
            let param = js_ident(item);
            // The key sees the plain item, destructured like the loop.
            let key_js = match key {
                Some(key) => format!("({}) => {}", pattern(item, unpack), js(key)),
                None => "null".into(),
            };
            let row_js = closure(&param, Some(row), counter);
            out.push_str(&format!(
                "  const {var} = __rt.each(() => {source}, {key_js}, {row_js});\n",
                source = js(source),
            ));
            var
        }

        Node::Component { at, name, args } => {
            let var = next_var(counter, "c");
            let fields: Vec<String> = args
                .iter()
                .map(|(prop, arg)| {
                    let value = match arg {
                        // A getter, so the child tracks what it reads.
                        Arg::Value(expr) => format!("() => {}", js(expr)),
                        Arg::Callback(callback) => callback_js(callback),
                        // Built by the child, where and when it places them.
                        Arg::Children(nodes) if nodes.is_empty() => "null".into(),
                        Arg::Children(nodes) => children_closure(nodes, counter),
                        Arg::Builder(Builder::Forward(name)) => js_ident(name),
                        Arg::Builder(Builder::Lambda { params, choice }) => builder_js(params, choice, counter),
                    };
                    format!("{prop}: {value}")
                })
                .collect();
            let props = if fields.is_empty() {
                String::new()
            } else {
                format!("{{ {} }}", fields.join(", "))
            };
            if let Some(calls) = counter.calls(*at) {
                out.push_str(&format!("  {calls};\n"));
            }
            out.push_str(&format!("  const {var} = {}({props});\n", js_ident(name)));
            var
        }

        Node::Router { at, routes, not_found, error } => {
            let var = next_var(counter, "router");
            let calls = counter.calls(*at);
            // Each page is built with `__p`, which reads one of its params:
            // a getter, like any prop, so a param that changes updates
            // only the nodes that read it.
            let page = |name: &str, params: Vec<&str>| {
                let fields: Vec<String> =
                    params.iter().map(|param| format!("{param}: () => __p({})", js_string(param))).collect();
                let props = if fields.is_empty() { String::new() } else { format!("{{ {} }}", fields.join(", ")) };
                let built = format!("{}({props})", js_ident(name));
                match &calls {
                    Some(calls) => format!("(__p) => ({calls}, {built})"),
                    None => format!("(__p) => {built}"),
                }
            };
            // In a release split by page, a page in a file of its own is
            // loaded the first time it shows.
            let route_page = |name: &str, params: Vec<&str>| match super::lazy_page(name) {
                Some((url, export)) => {
                    let build = page(&format!("__m.{export}"), params);
                    let build = build.replacen("(__p) => ", "", 1);
                    format!("(__p) => __rt.lazy({}, (__m) => {build})", js_string(&url))
                }
                None => page(name, params),
            };
            let table: Vec<String> = routes
                .iter()
                .map(|route| format!("    [{}, {}],
", js_string(&route.pattern), route_page(&route.page, route.params().collect())))
                .collect();
            let not_found = not_found.as_deref().map_or("null".to_string(), |name| page(name, Vec::new()));
            // Only a router with an error page passes one, so others compile as before.
            let error = match error {
                Some((name, true)) => format!(", {}", page(name, vec!["message"])),
                Some((name, false)) => format!(", {}", page(name, Vec::new())),
                None => String::new(),
            };
            out.push_str(&format!(
                "  const {var} = __rt.router([\n{}  ], {not_found}{error});\n",
                table.concat(),
            ));
            var
        }

        // The arguments go as live values: the caller's lambda reads them
        // with `.get()`, as a row reads its item.
        Node::Pick { builder, args, fallback, .. } => {
            let var = next_var(counter, "pick");
            let fallback = closure("", fallback.as_deref(), counter);
            out.push_str(&format!(
                "  const {var} = __rt.pick({}, {}, {fallback});\n",
                js_ident(builder),
                live_args(args),
            ));
            var
        }

        Node::Slot(name) => {
            let var = next_var(counter, "slot");
            out.push_str(&format!(
                "  const {var} = {name} ? {name}() : document.createDocumentFragment();\n",
                name = js_ident(name),
            ));
            var
        }
    }
}

/// Whether a link's or an image's address may start with `/`: a string that
/// does, or one worked out when the app runs.
fn within_app(value: &Expr) -> bool {
    match value {
        Expr::Str(text) => text.starts_with('/') && !text.starts_with("//"),
        Expr::Num(_) | Expr::Bool(_) | Expr::None => false,
        _ => true,
    }
}

/// The runtime function that sets one of `MEDIA_PROPS`.
fn media_setter(name: &str) -> Option<&'static str> {
    match name {
        "paused" => Some("mediaPaused"),
        "current_time" => Some("mediaSeek"),
        "volume" => Some("mediaVolume"),
        "playback_rate" => Some("mediaSpeed"),
        _ => None,
    }
}

/// Set what a video or an audio is doing: once, or each time the state it
/// reads changes.
fn emit_media_prop(var: &str, setter: &str, value: &Expr, out: &mut String) {
    let call = format!("__rt.{setter}({var}, {})", js(value));
    if value.is_dynamic() {
        out.push_str(&format!("  __rt.effect(() => {call});\n"));
    } else {
        out.push_str(&format!("  {call};\n"));
    }
}

/// A `srcset` whose addresses at `/...` are put under the app's folder, each
/// with its width or density after it: `"/a.png 1x, /a@2x.png 2x"`.
fn srcset_js(list: &str) -> String {
    let entries: Vec<String> = list
        .split(',')
        .map(|entry| {
            let entry = entry.trim();
            let (url, rest) = entry.split_once(char::is_whitespace).unwrap_or((entry, ""));
            let url = if url.starts_with('/') && !url.starts_with("//") {
                format!("__rt.appUrl({})", js_string(url))
            } else {
                js_string(url)
            };
            if rest.trim().is_empty() { url } else { format!("{url} + {}", js_string(&format!(" {}", rest.trim()))) }
        })
        .collect();
    format!("[{}].join(\", \")", entries.join(", "))
}

/// Write an address through `__rt.appUrl`, which puts the app's folder in
/// front of a path starting with `/`.
fn emit_url_attr(var: &str, name: &str, value: &Expr, out: &mut String) {
    let name_js = js_string(name);
    match value {
        Expr::Str(text) => out.push_str(&format!(
            "  {var}.setAttribute({name_js}, __rt.appUrl({}));\n",
            js_string(text),
        )),
        other if other.is_dynamic() => out.push_str(&format!(
            "  __rt.effect(() => __rt.attr({var}, {name_js}, __rt.appUrl({})));\n",
            js(other),
        )),
        other => out.push_str(&format!("  __rt.attr({var}, {name_js}, __rt.appUrl({}));\n", js(other))),
    }
}

/// Write an attribute: once if it is constant, or from an effect if it reads
/// state. `None` and `False` leave it off; `True` sets it empty.
pub(super) fn emit_attr(var: &str, name: &str, value: &Expr, out: &mut String) {
    let name_js = js_string(name);
    match value {
        Expr::Str(text) | Expr::Num(text) => out.push_str(&format!(
            "  {var}.setAttribute({name_js}, {value});\n",
            value = js_string(text),
        )),
        Expr::Bool(true) => out.push_str(&format!("  {var}.setAttribute({name_js}, \"\");\n")),
        Expr::Bool(false) | Expr::None => {}
        other if other.is_dynamic() => out.push_str(&format!(
            "  __rt.effect(() => __rt.attr({var}, {name_js}, {value}));\n",
            value = js(other),
        )),
        other => out.push_str(&format!(
            "  __rt.attr({var}, {name_js}, {value});\n",
            value = js(other),
        )),
    }
}

/// A lambda's body as a JavaScript call.
pub(super) fn action_js(action: &Action) -> String {
    match action {
        Action::Set { setter, arg } => format!("{}({})", js_ident(setter), js(arg)),
        Action::Call { callback, args } => {
            let args: Vec<String> = args.iter().map(js).collect();
            format!("{}({})", js_ident(callback), args.join(", "))
        }
        // One expression, so it fits anywhere a single call did.
        Action::Sequence(actions) => {
            let actions: Vec<String> = actions.iter().map(action_js).collect();
            format!("({})", actions.join(", "))
        }
        Action::If { test, then, otherwise } => {
            let otherwise = otherwise.as_deref().map_or("undefined".to_string(), action_js);
            format!("({} ? {} : {otherwise})", js(test), action_js(then))
        }
        Action::Cancel { function } => format!("{}.cancel()", js_ident(function)),
        Action::Navigate { to, replace: false, scroll: true } => format!("__rt.navigate({})", js(to)),
        Action::Navigate { to, replace: true, scroll: true } => format!("__rt.navigate({}, true)", js(to)),
        Action::Navigate { to, replace, scroll: false } => format!("__rt.navigate({}, {replace}, false)", js(to)),
        Action::Focus { id } => format!("__rt.focus({})", js(id)),
        Action::SetTheme { choice } => format!("__rt.setTheme({})", js(choice)),
    }
}

/// `{ headers: () => ..., credentials: "include" }`, or `None` when no
/// option was given. Headers are a getter, read when the request is made.
pub(super) fn options_js(options: &crate::ir::RequestOptions) -> Option<String> {
    let fields = option_fields(options);
    (!fields.is_empty()).then(|| format!("{{ {} }}", fields.join(", ")))
}

/// The fields of `options_js`'s object.
pub(super) fn option_fields(options: &crate::ir::RequestOptions) -> Vec<String> {
    let mut fields = Vec::new();
    if let Some(headers) = &options.headers {
        fields.push(format!("headers: () => {}", js(headers)));
    }
    if let Some(credentials) = &options.credentials {
        fields.push(format!("credentials: {}", js_string(credentials)));
    }
    // The function that retries comes with the count, so only an app that
    // retries ships it.
    if let Some(retries) = &options.retries {
        fields.push(format!("retries: () => {}, retrying: __rt.retrying", js(retries)));
    }
    // So does the function that reads as it arrives.
    if let Some(stream) = options.stream {
        let reading = match stream {
            crate::ir::Stream::Text => "__rt.streamText",
            crate::ir::Stream::Jsonl => "__rt.streamJsonl",
        };
        fields.push(format!("reading: {reading}, empty: {}", js(&stream.empty())));
    }
    fields
}

/// `code`, run later than the line around it (a handler's body, say), marked
/// so that a breakpoint on the Python line at `at` stops when it runs.
pub(super) fn stop_in(at: u32, code: &str) -> String {
    format!("{}{code}{}", crate::sourcemap::breakpoint(at), crate::sourcemap::resume())
}

/// A callback passed to a component, as a JavaScript function.
pub(super) fn callback_js(callback: &Callback) -> String {
    match callback {
        Callback::Lambda { params, action, at } => {
            let params: Vec<String> = params.iter().map(|param| js_ident(param)).collect();
            format!("({}) => {}", params.join(", "), stop_in(*at, &action_js(action)))
        }
        Callback::Forward(name) => js_ident(name),
    }
}

/// A builder for the elements passed as `children`: one node, or a fragment
/// holding several.
pub(super) fn children_closure(nodes: &[Node], counter: &mut Counter) -> String {
    if let [node] = nodes {
        return closure("", Some(node), counter);
    }
    let mut body = String::new();
    let fragment = next_var(counter, "frag");
    body.push_str(&format!("  const {fragment} = document.createDocumentFragment();\n"));
    for node in nodes {
        let child = emit_node(node, &mut body, counter);
        body.push_str(&format!("  {fragment}.appendChild({child});\n"));
    }
    let mut out = "() => {\n".to_string();
    for line in body.lines() {
        out.push_str("  ");
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&format!("    return {fragment};\n  }}"));
    out
}

/// The values given to a prop that builds elements: `[{ get: () => row.get() }]`.
fn live_args(args: &[Expr]) -> String {
    let args: Vec<String> = args.iter().map(|arg| format!("{{ get: () => {} }}", js(arg))).collect();
    format!("[{}]", args.join(", "))
}

/// A caller's `lambda row, key: ...` for a prop that builds elements: a
/// function of the live values that returns a chooser, which gives the
/// branch to build, or `null` for `None`. Each branch is one function, made
/// once per call, so `__rt.pick` can tell when the choice changes.
fn builder_js(params: &[String], choice: &Choice, counter: &mut Counter) -> String {
    let mut builds = Vec::new();
    let chooser = choice_js(choice, &mut builds, counter);
    let params: Vec<String> = params.iter().map(|param| js_ident(param)).collect();
    let mut out = format!("({}) => {{\n", params.join(", "));
    for (name, build) in &builds {
        // One level deeper than a closure is written for.
        let build = build.replace('\n', "\n  ");
        out.push_str(&format!("    const {name} = {build};\n"));
    }
    out.push_str(&format!("    return () => {chooser};\n  }}"));
    out
}

fn choice_js(choice: &Choice, builds: &mut Vec<(String, String)>, counter: &mut Counter) -> String {
    match choice {
        Choice::Nothing => "null".into(),
        Choice::Build(node) => {
            let build = closure("", Some(node), counter);
            let name = next_var(counter, "build");
            builds.push((name.clone(), build));
            name
        }
        Choice::When { test, then, otherwise } => {
            let then = choice_js(then, builds, counter);
            let otherwise = choice_js(otherwise, builds, counter);
            format!("({} ? {then} : {otherwise})", js(test))
        }
        // Another chooser: its `null` is this one's, or goes on to `otherwise`.
        Choice::Given { builder, args, otherwise, .. } => {
            let name = next_var(counter, "given");
            builds.push((name.clone(), format!("__rt.given({}, {})", js_ident(builder), live_args(args))));
            match otherwise.as_ref() {
                Choice::Nothing => format!("{name}()"),
                otherwise => format!("({name}() ?? {})", choice_js(otherwise, builds, counter)),
            }
        }
    }
}

/// Emit a builder closure for a branch or a list row, or `null` for `None`.
///
/// Builders run only when needed, so a hidden branch is never constructed.
pub(super) fn closure(param: &str, node: Option<&Node>, counter: &mut Counter) -> String {
    let Some(node) = node else {
        return "null".into();
    };
    let mut body = String::new();
    let root = emit_node(node, &mut body, counter);

    let mut out = format!("({param}) => {{\n");
    for line in body.lines() {
        out.push_str("  ");
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&format!("    return {root};\n  }}"));
    out
}
