//! The routes, from the description's paths.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::names::{self, Route};
use super::shown;
use super::types::{Hint, Types};

/// The methods a page can call, in the order they are listed.
pub const METHODS: &[&str] = &["get", "post", "put", "patch", "delete"];

/// A path, cut where values go in: `/api/products/`, then `{product_id}`.
#[derive(Debug, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    /// The parameter's name in the description.
    Value(String),
}

pub struct Parameter {
    /// What the backend calls it.
    pub wire: String,
    /// What a page calls it.
    pub name: String,
    pub hint: Hint,
    pub required: bool,
}

/// One function of the file.
pub struct Address {
    pub name: String,
    pub path: Vec<Piece>,
    pub values: Vec<Parameter>,
    pub options: Vec<Parameter>,
    /// "GET. Gives `list[Product]`."
    pub about: String,
}

impl Address {
    /// Whether it is at `base`, or in it.
    pub fn is_at(&self, base: &str) -> bool {
        let Some(Piece::Text(start)) = self.path.first() else { return false };
        start.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }

    pub fn put_at(&mut self, base: &str) {
        if let Some(Piece::Text(start)) = self.path.first_mut() {
            start.insert_str(0, base);
        }
    }
}

/// Something to tell the developer, with the routes it is about.
#[derive(Default)]
pub struct Notes(pub BTreeMap<String, BTreeSet<String>>);

impl Notes {
    fn add(&mut self, note: String, route: &str) {
        self.0.entry(note).or_default().insert(route.to_string());
    }

    /// A note about the whole backend.
    pub fn say(&mut self, note: String) {
        self.0.entry(note).or_default();
    }
}

/// The path, if a page can call it. It is on the page's own server: it
/// starts with one `/`, and nothing in it can lead to another host, another
/// folder, or a query.
fn pieces(path: &str) -> Result<Vec<Piece>, String> {
    let refuse = |why: &str| Err(format!("the path {} {why}", shown(path)));
    if !path.starts_with('/') || path.starts_with("//") {
        return refuse("must start with one `/`");
    }
    if path.split('/').any(|segment| segment == "." || segment == "..") {
        return refuse("has a `.` or `..` in it, which a browser takes away");
    }
    let mut found = Vec::new();
    let mut rest = path;
    while !rest.is_empty() {
        let (text, after) = rest.split_once('{').map_or((rest, None), |(text, after)| (text, Some(after)));
        if let Some(bad) = text.chars().find(|c| !c.is_ascii_alphanumeric() && !"/-._~!$&'()*+,;=:@".contains(*c)) {
            return refuse(&format!("has {} in it, which a path can't", shown(&bad.to_string())));
        }
        if !text.is_empty() {
            found.push(Piece::Text(text.to_string()));
        }
        let Some(after) = after else { break };
        let Some((name, after)) = after.split_once('}').filter(|(name, _)| !name.is_empty() && !name.contains(['{', '/']))
        else {
            return refuse("has a `{` that isn't a value's name");
        };
        found.push(Piece::Value(name.to_string()));
        rest = after;
    }
    Ok(found)
}

/// The schema of the JSON in a `content`. None if it holds only other kinds.
fn json(content: &Value) -> Option<&Value> {
    let kinds = content.as_object()?;
    let (_, media) = kinds.iter().find(|(kind, _)| {
        let kind = kind.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
        kind == "application/json" || kind.ends_with("+json")
    })?;
    Some(media.get("schema").unwrap_or(&Value::Null))
}

/// What a route sends back.
enum Answer<'a> {
    Json(&'a Value),
    Nothing,
    Unsaid,
    OtherThanJson,
}

fn answer(operation: &Value) -> Answer<'_> {
    let mut good: Vec<(&String, &Value)> = operation["responses"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(status, _)| status.len() == 3 && status.starts_with('2'))
        .collect();
    good.sort_by_key(|(status, _)| *status);
    let said = |(_, response): &&(&String, &Value)| response["content"].as_object().is_some_and(|all| !all.is_empty());
    if let Some(schema) = good.iter().find_map(|(_, response)| json(&response["content"])) {
        Answer::Json(schema)
    } else if good.iter().any(|one| said(&one)) {
        Answer::OtherThanJson
    } else if good.first().is_some_and(|(status, _)| matches!(status.as_str(), "204" | "205")) {
        Answer::Nothing
    } else {
        Answer::Unsaid
    }
}

/// The most values one address may take. Real routes take a few dozen, and
/// they are compared with each other, so a description with tens of
/// thousands would never be done.
const MOST_VALUES: usize = 500;

/// Parts of a name that say its value is a secret.
const SECRET: &[&str] = &["token", "secret", "password", "api_key", "apikey", "access_key"];

/// The notes on what a page must send besides the address and the body.
fn note_keys(description: &Value, operation: &Value, parameters: &[&Value], route: &str, notes: &mut Notes) {
    for parameter in parameters {
        let name = parameter["name"].as_str().unwrap_or_default();
        let plain = name.to_ascii_lowercase().replace('-', "_");
        if parameter["in"] == "header" && parameter["required"] == true {
            notes.add(format!("needs the header {}, in `headers=`", shown(name)), route);
        }
        if parameter["in"] == "query" && SECRET.iter().any(|word| plain.contains(word)) {
            notes.add(
                format!("takes {} in the address, which servers and browsers keep in logs. A header is safer", shown(name)),
                route,
            );
        }
    }
    let security = operation.get("security").unwrap_or(&description["security"]);
    for name in security.as_array().into_iter().flatten().filter_map(Value::as_object).flat_map(|one| one.keys()) {
        let scheme = &description["components"]["securitySchemes"][name.as_str()];
        let key = shown(scheme["name"].as_str().unwrap_or_default());
        let note = match (scheme["type"].as_str(), scheme["in"].as_str()) {
            (Some("apiKey"), Some("query")) => format!(
                "takes a key in the address, {key}, which servers and browsers keep in logs. It isn't in the file: \
                 a header is safer"
            ),
            (Some("apiKey"), Some("cookie")) => format!("needs sign-in, with the cookie {key}"),
            (Some("apiKey"), _) => format!("needs sign-in: the header {key}, in `headers=`"),
            _ => "needs sign-in: the header \"Authorization\", in `headers=`".to_string(),
        };
        notes.add(note, route);
    }
}

/// A route, read but not yet named.
struct Found<'a> {
    method: &'static str,
    path: &'a str,
    operation: &'a Value,
    pieces: Vec<Piece>,
    values: Vec<Parameter>,
    options: Vec<Parameter>,
    takes: Option<Hint>,
    gives: Option<Hint>,
}

/// Every route a page can call, and what to tell the developer.
pub fn addresses<'a>(description: &'a Value, types: &mut Types<'a>) -> Result<(Vec<Address>, Notes), String> {
    let mut notes = Notes::default();
    let mut found: Vec<Found> = Vec::new();
    let mut paths: Vec<(&String, &Value)> = description["paths"].as_object().into_iter().flatten().collect();
    paths.sort_by_key(|(path, _)| *path);
    for (path, item) in paths {
        for (method, operation) in METHODS.iter().filter_map(|method| Some((*method, item.get(*method)?))) {
            let route = format!("{} {}", method.to_ascii_uppercase(), shown(path).trim_matches('"'));
            let body = &operation["requestBody"];
            let takes = json(&body["content"]);
            let answer = answer(operation);
            if body.is_object() && takes.is_none() || matches!(answer, Answer::OtherThanJson) {
                notes.add("isn't in the file: it takes or gives something other than JSON".to_string(), &route);
                continue;
            }
            // What FastAPI makes of a `list[int]` or a model with no `Query()`.
            if method == "get" && takes.is_some() {
                notes.add(
                    "takes a body, which a browser can't send with GET. To take it from the address, use `Query()` in \
                     the backend: `ids: list[int] = Query()`"
                        .to_string(),
                    &route,
                );
            }
            let given = [operation, item].iter().filter_map(|of| of["parameters"].as_array()).map(Vec::len).sum::<usize>();
            if given.max(path.matches('{').count()) > MOST_VALUES {
                return Err(format!("{route} takes more than {MOST_VALUES} values"));
            }
            // An option for the whole path, unless the route has its own.
            let mut parameters: Vec<&Value> = Vec::new();
            for parameter in [operation, item].iter().filter_map(|of| of["parameters"].as_array()).flatten() {
                if parameter.get("$ref").is_some() {
                    return Err(format!("{route} refers to an option written elsewhere, which spidder can't read"));
                }
                if !parameters.iter().any(|one| one["name"] == parameter["name"] && one["in"] == parameter["in"]) {
                    parameters.push(parameter);
                }
            }
            note_keys(description, operation, &parameters, &route, &mut notes);

            let pieces = pieces(path)?;
            let mut names_used = BTreeSet::new();
            let mut name = |wire: &str| {
                let mut name = names::parameter(wire);
                while !names_used.insert(name.clone()) {
                    name.push('_');
                }
                name
            };
            let mut values: Vec<Parameter> = Vec::new();
            for piece in &pieces {
                let Piece::Value(wire) = piece else { continue };
                if values.iter().any(|value| value.wire == *wire) {
                    continue;
                }
                let schema = parameters.iter().find(|one| one["in"] == "path" && one["name"] == **wire);
                let hint = match schema.and_then(|one| one.get("schema")) {
                    Some(schema) => types.hint(schema)?.in_address(),
                    None => Hint::Str,
                };
                values.push(Parameter { wire: wire.clone(), name: name(wire), hint, required: true });
            }
            let mut options: Vec<Parameter> = Vec::new();
            for parameter in parameters.iter().filter(|one| one["in"] == "query") {
                let Some(wire) = parameter["name"].as_str().filter(|name| !name.is_empty()) else { continue };
                let wire = wire.to_string();
                let hint = types.hint(parameter.get("schema").unwrap_or(&Value::Null))?.in_address();
                options.push(Parameter { name: name(&wire), wire, hint, required: parameter["required"] == true });
            }
            options.sort_by_key(|option| !option.required);

            let gives = match answer {
                Answer::Json(schema) => Some(types.hint(schema)?),
                Answer::Nothing => Some(Hint::Nothing),
                Answer::Unsaid | Answer::OtherThanJson => None,
            };
            if matches!(gives, None | Some(Hint::Any)) {
                notes.add("doesn't say what it gives. A response model in the backend gives it a type".to_string(), &route);
            }
            found.push(Found { method, path, operation, pieces, values, options, takes: None, gives });
            if found.len() > names::MOST_ROUTES {
                return Err(format!("it has more than {} routes", names::MOST_ROUTES));
            }
        }
    }
    types.send()?;
    for one in &mut found {
        if let Some(schema) = json(&one.operation["requestBody"]["content"]) {
            one.takes = Some(types.hint(schema)?);
        }
    }
    let names = types.finish()?;
    for one in &mut found {
        one.takes = one.takes.take().map(|hint| hint.renamed(&names));
    }
    Ok((named(found), notes))
}

/// Give each its name, and make one function of two methods of a route.
fn named(found: Vec<Found>) -> Vec<Address> {
    let routes: Vec<Route> = found
        .iter()
        .map(|one| Route {
            method: one.method,
            path: one.path,
            operation_id: one.operation["operationId"].as_str(),
            shape: format!(
                "{} {:?}",
                one.path,
                one.options.iter().map(|o| (&o.wire, o.hint.to_string(), o.required)).collect::<Vec<_>>()
            ),
        })
        .collect();
    let names = names::functions(&routes);
    drop(routes);
    let mut addresses: BTreeMap<String, Address> = BTreeMap::new();
    for (name, one) in names.into_iter().zip(found) {
        let gives = match &one.gives {
            Some(Hint::Nothing) => "gives nothing".to_string(),
            Some(hint) => format!("gives `{hint}`"),
            None => "gives `Any`".to_string(),
        };
        let about = match &one.takes {
            Some(hint) => format!("{}. Takes `{hint}`, {gives}.", one.method.to_ascii_uppercase()),
            None => format!("{}. G{}.", one.method.to_ascii_uppercase(), &gives[1..]),
        };
        match addresses.get_mut(&name) {
            Some(same) => same.about = format!("{} {about}", same.about),
            None => {
                let Found { pieces: path, values, options, .. } = one;
                addresses.insert(name.clone(), Address { name, path, values, options, about });
            }
        }
    }
    addresses.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_on_the_pages_own_server() {
        let text = |text: &str| Piece::Text(text.to_string());
        let value = |name: &str| Piece::Value(name.to_string());
        assert_eq!(pieces("/api/a").unwrap(), [text("/api/a")]);
        assert_eq!(pieces("/{a}/b/{c-d}.csv").unwrap(), [text("/"), value("a"), text("/b/"), value("c-d"), text(".csv")]);
        for bad in [
            "", "api", "//evil.example/x", "/\\evil.example", "\\\\evil.example", "https://evil.example", "/a/../b",
            "/a/.", "/..", "/a?b=1", "/a#b", "/a b", "/a\nb", "/a%2e%2e/b", "/a{", "/a{}", "/a}", "/a{b{c}}", "/{a/b}",
            "/a\"b", "/caf\u{e9}", "/a\u{202e}b", "\u{ff0f}a",
        ] {
            assert!(pieces(bad).is_err(), "{bad:?} was taken");
        }
    }
}
