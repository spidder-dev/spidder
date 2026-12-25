//! `Router({"/": Home, "/users/<id>": User}, not_found=NotFound, error=Oops)`:
//! the table of an app's pages, read and checked when the app is compiled.
//!
//! The table is not a value at run time. Each page must be a component this
//! file can call, and each `<param>` in a pattern must be one of the page's
//! props, so a mistake in the table is a compile error on its line.

use super::*;
use crate::ir::{Route, Segment};

impl<'a> Analyser<'a> {
    /// Analyse a call to `Router`.
    pub(super) fn router(&self, call: &ast::ExprCall) -> Result<Node, CompileError> {
        let offset = call.range().start();
        let [PyExpr::Dict(table)] = call.arguments.args.as_ref() else {
            return Err(CompileError::new(ErrorKind::RouterTable, offset));
        };

        let mut not_found = None;
        let mut error = None;
        for keyword in &call.arguments.keywords {
            match keyword.arg.as_ref().map(|id| id.as_str()) {
                Some("not_found") => {
                    let page = self.route_page(&keyword.value, Page::NotFound)?;
                    if let Some(param) = page.params.iter().find(|param| param.default.is_none()) {
                        return Err(CompileError::new(
                            ErrorKind::NotFoundProps { page: page.name.clone(), name: param.name.clone() },
                            keyword.value.range().start(),
                        ));
                    }
                    not_found = Some(page.name.clone());
                }
                Some("error") => {
                    let page = self.route_page(&keyword.value, Page::Error)?;
                    let at = keyword.value.range().start();
                    // It is given the error's text as `message`, and nothing else.
                    if let Some(param) =
                        page.params.iter().find(|param| param.default.is_none() && param.name != "message")
                    {
                        // Without a `message` of its own, the parameter is most
                        // likely it under another name: a default would hide the error.
                        let fix = if page.param("message").is_none() {
                            format!("Name it `message`, so the page sees the error: `def {}(message: str)`", page.name)
                        } else {
                            format!("Give `{}` a default", param.name)
                        };
                        return Err(CompileError::new(
                            ErrorKind::ErrorPageProps { page: page.name.clone(), name: param.name.clone(), fix },
                            at,
                        ));
                    }
                    let message = page.param("message");
                    if let Some(param) = message {
                        let hint = param.hint.as_deref().filter(|hint| *hint != "str");
                        if param.role != PropRole::Value || hint.is_some() {
                            return Err(CompileError::new(
                                ErrorKind::ErrorPageMessage {
                                    page: page.name.clone(),
                                    hint: hint.unwrap_or("a callback").to_string(),
                                },
                                at,
                            ));
                        }
                    }
                    error = Some((page.name.clone(), message.is_some()));
                }
                _ => return Err(CompileError::new(ErrorKind::RouterKeyword, keyword.range().start())),
            }
        }

        let mut routes: Vec<(Route, TextSize)> = Vec::new();
        for item in &table.items {
            let Some(key) = &item.key else {
                return Err(CompileError::new(ErrorKind::RouterTable, item.value.range().start()));
            };
            let PyExpr::StringLiteral(literal) = key else {
                return Err(CompileError::new(ErrorKind::RoutePattern, key.range().start()));
            };
            let pattern = literal.value.to_str().to_string();
            let segments = segments(&pattern)
                .map_err(|kind| CompileError::new(kind, key.range().start()))?;
            let page = self.route_page(&item.value, Page::Path)?;
            let route = Route { pattern, segments, page: page.name.clone() };
            self.check_route_props(&route, page, item.value.range().start())?;

            // Two patterns that match the same paths would leave the choice
            // to the order of the table: say so instead.
            if let Some((other, _)) = routes.iter().find(|(other, _)| same_shape(other, &route)) {
                return Err(CompileError::new(
                    ErrorKind::RouteClash { pattern: route.pattern, other: other.pattern.clone() },
                    key.range().start(),
                ));
            }
            routes.push((route, key.range().start()));
        }
        if routes.is_empty() {
            return Err(CompileError::new(ErrorKind::RouterTable, offset));
        }

        Ok(Node::Router {
            at: offset.to_u32(),
            routes: routes.into_iter().map(|(route, _)| route).collect(),
            not_found,
            error,
        })
    }

    /// A page in the table, or the `not_found` or `error` page: the name of a
    /// component this file can call.
    fn route_page(&self, value: &PyExpr, page: Page) -> Result<&'a Signature, CompileError> {
        let offset = value.range().start();
        match value {
            PyExpr::Name(name) => self.signature(name.id.as_str()).ok_or_else(|| {
                CompileError::new(ErrorKind::RoutePageUnknown { name: name.id.to_string() }, offset)
            }),
            // `Home()` builds a page; the table wants the component itself.
            PyExpr::Call(call) => match call.func.as_ref() {
                PyExpr::Name(name) if self.signature(name.id.as_str()).is_some() => {
                    let when = match page {
                        Page::Path => "when its path is visited, and gives it the path's params as props",
                        Page::NotFound => "when no path matches, and gives it no props",
                        Page::Error => "when a page raises an error, and gives it the error's text as `message`",
                    };
                    Err(CompileError::new(ErrorKind::RoutePageCalled { name: name.id.to_string(), when }, offset))
                }
                _ => Err(CompileError::new(ErrorKind::RoutePage { found: "a call".into() }, offset)),
            },
            _ => Err(CompileError::new(ErrorKind::RoutePage { found: "a value".into() }, offset)),
        }
    }

    /// Each param must be a text prop of the page, and every prop the page
    /// needs must come from a param.
    fn check_route_props(&self, route: &Route, page: &Signature, offset: TextSize) -> Result<(), CompileError> {
        for name in route.params() {
            let param = page.param(name).filter(|param| param.role == PropRole::Value);
            let Some(param) = param else {
                let props: Vec<&str> = page
                    .params
                    .iter()
                    .filter(|param| param.role == PropRole::Value)
                    .map(|param| param.name.as_str())
                    .collect();
                return Err(CompileError::new(
                    ErrorKind::RouteParamNotProp {
                        page: page.name.clone(),
                        name: name.to_string(),
                        props: if props.is_empty() { "no props".into() } else { props.join(", ") },
                    },
                    offset,
                ));
            };
            if let Some(hint) = param.hint.as_deref().filter(|hint| *hint != "str") {
                return Err(CompileError::new(
                    ErrorKind::RouteParamKind { page: page.name.clone(), name: name.to_string(), hint: hint.to_string() },
                    offset,
                ));
            }
        }
        if let Some(param) =
            page.params.iter().find(|param| param.default.is_none() && !route.params().any(|name| name == param.name))
        {
            return Err(CompileError::new(
                ErrorKind::RouteMissingProp {
                    page: page.name.clone(),
                    name: param.name.clone(),
                    pattern: route.pattern.clone(),
                },
                offset,
            ));
        }
        Ok(())
    }
}

/// Which of the router's pages a component is given as.
#[derive(Clone, Copy)]
enum Page {
    /// A path's, in the table.
    Path,
    /// `not_found=`.
    NotFound,
    /// `error=`.
    Error,
}

/// Split `/users/<id>` into its segments. A trailing slash is ignored, as
/// the runtime ignores one in the URL.
fn segments(pattern: &str) -> Result<Vec<Segment>, ErrorKind> {
    let Some(rest) = pattern.strip_prefix('/') else {
        return Err(ErrorKind::RoutePattern);
    };
    let mut segments = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    for (index, part) in rest.split('/').enumerate() {
        // `/` and `/users/` end in an empty part; one in the middle is `//`.
        if part.is_empty() {
            if index == rest.split('/').count() - 1 {
                continue;
            }
            return Err(ErrorKind::RouteSegment { pattern: pattern.to_string(), problem: "an empty part (`//`)" });
        }
        if let Some(name) = part.strip_prefix('<').and_then(|part| part.strip_suffix('>')) {
            if !is_identifier(name) {
                return Err(ErrorKind::RouteSegment {
                    pattern: pattern.to_string(),
                    problem: "a param that is not a Python name, e.g. `<user_id>`",
                });
            }
            if names.contains(&name) {
                return Err(ErrorKind::RouteSegment { pattern: pattern.to_string(), problem: "the same param twice" });
            }
            names.push(name);
            segments.push(Segment::Param(name.to_string()));
        } else if part.contains(['<', '>', '?', '#', '*']) {
            return Err(ErrorKind::RouteSegment {
                pattern: pattern.to_string(),
                problem: "a part with `<`, `>`, `?`, `#` or `*` in it. A param is a whole part, `/users/<id>`",
            });
        } else {
            segments.push(Segment::Fixed(part.to_string()));
        }
    }
    Ok(segments)
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
        && chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
}

/// Whether two patterns match exactly the same paths: the same fixed text
/// in the same places, and params in the same places, whatever their names.
fn same_shape(a: &Route, b: &Route) -> bool {
    a.segments.len() == b.segments.len()
        && a.segments.iter().zip(&b.segments).all(|pair| match pair {
            (Segment::Fixed(x), Segment::Fixed(y)) => x == y,
            (Segment::Param(_), Segment::Param(_)) => true,
            _ => false,
        })
}
