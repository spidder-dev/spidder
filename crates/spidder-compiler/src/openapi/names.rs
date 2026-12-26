//! Names in the file, from names in the description.
//!
//! A name in a description is text somebody else wrote. What comes out of
//! here is always a plain ASCII Python name that means nothing else in the
//! file: letters, digits and underscores, not a keyword, not `str`, not a
//! helper of the file's own.

use sha2::{Digest, Sha256};

/// The longest name written. Past it, a name is cut, and the rules for two
/// of the same name apply.
const LONGEST: usize = 80;

const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
    "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
    "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// What the file itself uses.
const TAKEN: &[&str] = &[
    "Any", "NotRequired", "TypedDict", "ValueError", "_part", "_query", "annotations", "bool", "dict", "float", "int",
    "isinstance", "list", "quote", "str", "urlencode",
];

/// Function names that say what is done and not to what. A route's function
/// called one of these gets the words of its path: `list` at
/// `/api/products` is `list_products`.
const BARE: &[&str] = &[
    "add", "all", "create", "delete", "destroy", "detail", "edit", "fetch", "find", "get", "index", "insert", "list",
    "main", "new", "one", "patch", "post", "put", "query", "read", "remove", "retrieve", "root", "save", "search",
    "show", "store", "submit", "update", "view",
];

pub fn is_identifier(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= LONGEST
        && !text.starts_with(|c: char| c.is_ascii_digit())
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !KEYWORDS.contains(&text)
}

/// Whether a class can have a field of this name. `class` can't be one, and
/// Python changes the name of one that starts with two underscores.
pub fn is_field(text: &str) -> bool {
    is_identifier(text) && !text.starts_with("__")
}

/// The words of a name: `findPetsByStatus`, `find-pets-by-status` and
/// `find_pets_by_status` have the same four.
fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let chars: Vec<char> = text.chars().take(1000).collect();
    let mut word = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            words.push(std::mem::take(&mut word));
            continue;
        }
        let before = i.checked_sub(1).map(|i| chars[i]);
        let after = chars.get(i + 1);
        let starts = c.is_ascii_uppercase()
            && (before.is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                || before.is_some_and(|b| b.is_ascii_uppercase()) && after.is_some_and(|a| a.is_ascii_lowercase()));
        if starts {
            words.push(std::mem::take(&mut word));
        }
        word.push(c.to_ascii_lowercase());
    }
    words.push(word);
    words.retain(|word| !word.is_empty());
    words
}

fn snake(text: &str) -> String {
    let mut name = words(text).join("_");
    name.truncate(LONGEST);
    name.trim_end_matches('_').to_string()
}

/// `a1f3`: tells two things apart that came out with the same name. It
/// depends on the thing alone, so it stays when others come and go.
pub fn mark(of: &str) -> String {
    Sha256::digest(of.as_bytes()).iter().take(3).map(|byte| format!("{byte:02x}")).collect()
}

/// What FastAPI adds to the name of a model it gives, if it takes a different
/// one: `Item-Output`, beside `Item-Input`.
pub const OUTPUT: &str = "-Output";

/// The class for a model, before two of the same name are told apart.
/// `Page_Item_`, what FastAPI calls `Page[Item]`, is `PageItem`. A page
/// mostly reads, so `Item-Output` is `Item`, and `Item-Input` is `ItemInput`.
pub fn class(model: &str) -> String {
    let model = model.strip_suffix(OUTPUT).filter(|model| !model.is_empty()).unwrap_or(model);
    let fits = |name: &str| {
        is_identifier(name) && !name.starts_with('_') && !name.ends_with("_url") && !TAKEN.contains(&name)
    };
    if fits(model) && !model.ends_with('_') {
        return model.to_string();
    }
    let mut name: String = model
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(|part| part[..1].to_ascii_uppercase() + &part[1..])
        .collect();
    name.truncate(LONGEST - "Model".len());
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert_str(0, "Model");
    }
    if !fits(&name) {
        name.push_str("Model");
    }
    name
}

/// What a page passes for an option or a part of a path: `from` is `from_`,
/// `page-size` is `page_size`.
pub fn parameter(name: &str) -> String {
    let fits = |name: &str| is_field(name) && !TAKEN.contains(&name);
    if fits(name) {
        return name.to_string();
    }
    let mut plain: String =
        name.chars().take(LONGEST - 6).map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    plain = plain.trim_matches('_').to_string();
    if plain.is_empty() || plain.starts_with(|c: char| c.is_ascii_digit()) {
        plain.insert_str(0, "value_");
    }
    if !fits(&plain) {
        plain.push('_');
    }
    plain
}

/// The route's own function, `list_products`, from the operationId. FastAPI
/// makes one of the function's name, the path and a method, and for a route
/// with several methods, any of them. One the backend chose is used as it is.
fn own_function(operation_id: &str, path: &str) -> String {
    let path: String = path.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let own = without_method(operation_id).strip_suffix(&path);
    snake(own.unwrap_or(operation_id))
}

/// An operationId without the method FastAPI puts at its end.
pub fn without_method(operation_id: &str) -> &str {
    super::read::METHODS
        .iter()
        .chain(&["head", "options", "trace"])
        .find_map(|method| operation_id.strip_suffix(method)?.strip_suffix('_'))
        .unwrap_or(operation_id)
}

/// The words of a path: `/api/orders/{order_id}/files` is
/// `orders_by_order_id_files`. `api` and a version at its start say nothing.
fn path_words(path: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for segment in path.split('/').filter(|segment| !segment.is_empty()) {
        let version = segment.strip_prefix('v').is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if parts.is_empty() && (segment == "api" || version) {
            continue;
        }
        let word = snake(segment);
        parts.push(if segment.starts_with('{') { format!("by_{word}") } else { word });
    }
    parts.retain(|part| !part.is_empty());
    if parts.is_empty() { "root".to_string() } else { parts.join("_") }
}

/// What a route's function is named from.
pub struct Route<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub operation_id: Option<&'a str>,
    /// Two routes whose addresses are made the same way can share one.
    pub shape: String,
}

/// A name for the address of each route. The same description always gives
/// the same names, whatever order it is written in.
///
/// 1. The route's own function: `list_products_url`.
/// 2. With the words of the path, if that says nothing (`list`), or if
///    routes with different paths have it.
/// 3. With the method, if one path has it twice with different options.
/// 4. With a mark made from the route, if two are still the same.
pub fn functions(routes: &[Route]) -> Vec<String> {
    let mut names: Vec<String> = routes
        .iter()
        .map(|route| {
            let own = route.operation_id.map(|id| own_function(id, route.path)).unwrap_or_default();
            let own = own.strip_suffix("_url").unwrap_or(&own).to_string();
            if own.is_empty() || own.starts_with(|c: char| c.is_ascii_digit()) {
                format!("{}_{}", route.method, path_words(route.path))
            } else if BARE.contains(&own.as_str()) {
                format!("{own}_{}", path_words(route.path))
            } else {
                own
            }
        })
        .collect();
    let add = |names: &mut Vec<String>, differ: &dyn Fn(&Route, &Route) -> bool, more: &dyn Fn(&Route) -> String| {
        let clash: Vec<bool> = (0..routes.len())
            .map(|i| (0..routes.len()).any(|j| names[i] == names[j] && differ(&routes[i], &routes[j])))
            .collect();
        for (i, _) in clash.iter().enumerate().filter(|(_, clash)| **clash) {
            let more = more(&routes[i]);
            // A bare name has its path already.
            if !names[i].ends_with(&more) {
                names[i] = format!("{}_{more}", names[i]);
            }
        }
    };
    add(&mut names, &|a, b| a.path != b.path, &|route| path_words(route.path));
    add(&mut names, &|a, b| a.path == b.path && a.shape != b.shape, &|route| route.method.to_string());
    for name in &mut names {
        name.truncate(LONGEST);
    }
    add(&mut names, &|a, b| a.shape != b.shape, &|route| mark(&format!("{} {}", route.method, route.path)));
    names.into_iter().map(|name| format!("{name}_url")).collect()
}

/// `functions` compares every route with every other, and `add` runs it
/// three times: this many keep it well under a second.
pub const MOST_ROUTES: usize = 5000;
