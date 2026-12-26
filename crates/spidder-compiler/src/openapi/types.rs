//! Types, from the description's schemas.
//!
//! Only what a page can use: `str`, numbers, `bool`, lists, dicts, and a
//! class for each model. What a schema says beyond that (formats, limits,
//! allowed values) is the backend's to check. A schema that says nothing is
//! `Any`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use serde_json::Value;

use super::names;
use super::shown;

/// How far schemas may refer to one another without a model between them.
const DEEPEST: usize = 50;
/// The most parts one type may have. Past it, `Any`: a few short schemas
/// that use each other can describe a type too long to write.
const LARGEST: usize = 40;
/// The most fields a model may have, and the most models there may be. Far
/// past any real backend's, and few enough that the file made from a
/// description somebody made to be slow still compiles in a moment.
pub const MOST_FIELDS: usize = 2000;
const MOST_MODELS: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hint {
    Any,
    Nothing,
    Str,
    Int,
    Float,
    Bool,
    List(Box<Hint>),
    Dict(Box<Hint>),
    /// One of the file's own classes.
    Model(String),
    Either(Vec<Hint>),
}

impl fmt::Display for Hint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Hint::Any => f.write_str("Any"),
            Hint::Nothing => f.write_str("None"),
            Hint::Str => f.write_str("str"),
            Hint::Int => f.write_str("int"),
            Hint::Float => f.write_str("float"),
            Hint::Bool => f.write_str("bool"),
            Hint::List(of) => write!(f, "list[{of}]"),
            Hint::Dict(of) => write!(f, "dict[str, {of}]"),
            Hint::Model(name) => f.write_str(name),
            Hint::Either(all) => {
                f.write_str(&all.iter().map(Hint::to_string).collect::<Vec<_>>().join(" | "))
            }
        }
    }
}

impl Hint {
    /// Any of these: each once, `None` last, and `Any` if one of them is.
    pub fn either(of: impl IntoIterator<Item = Hint>) -> Hint {
        let mut all: Vec<Hint> = Vec::new();
        for hint in of {
            for one in if let Hint::Either(more) = hint { more } else { vec![hint] } {
                // Past the most parts a type may have, `at` makes it `Any`,
                // so the rest needn't be compared.
                if all.len() < LARGEST + 10 && !all.contains(&one) || one == Hint::Any {
                    all.push(one);
                }
            }
        }
        if all.contains(&Hint::Any) || all.is_empty() {
            return Hint::Any;
        }
        // Python's `float` takes a whole number.
        if all.contains(&Hint::Float) {
            all.retain(|one| *one != Hint::Int);
        }
        all.sort_by_key(|one| *one == Hint::Nothing);
        if all.len() == 1 { all.remove(0) } else { Hint::Either(all) }
    }

    pub fn or_nothing(self) -> Hint {
        Hint::either([self, Hint::Nothing])
    }

    fn parts(&self) -> usize {
        match self {
            Hint::List(of) | Hint::Dict(of) => 1 + of.parts(),
            Hint::Either(all) => all.iter().map(Hint::parts).sum(),
            _ => 1,
        }
    }

    pub fn has_model(&self) -> bool {
        match self {
            Hint::Model(_) => true,
            Hint::List(of) | Hint::Dict(of) => of.has_model(),
            Hint::Either(all) => all.iter().any(Hint::has_model),
            _ => false,
        }
    }

    pub fn has_any(&self) -> bool {
        match self {
            Hint::Any => true,
            Hint::List(of) | Hint::Dict(of) => of.has_any(),
            Hint::Either(all) => all.iter().any(Hint::has_any),
            _ => false,
        }
    }

    fn may_be_nothing(&self) -> bool {
        match self {
            Hint::Nothing => true,
            Hint::Either(all) => all.contains(&Hint::Nothing),
            _ => false,
        }
    }

    /// Each model in it.
    fn each_model(&self, found: &mut impl FnMut(&str)) {
        match self {
            Hint::Model(name) => found(name),
            Hint::List(of) | Hint::Dict(of) => of.each_model(found),
            Hint::Either(all) => all.iter().for_each(|one| one.each_model(found)),
            _ => {}
        }
    }

    /// The same, with the models that have another name in `names` by that.
    pub fn renamed(self, names: &HashMap<String, String>) -> Hint {
        match self {
            Hint::Model(name) => Hint::Model(names.get(&name).cloned().unwrap_or(name)),
            Hint::List(of) => Hint::List(Box::new(of.renamed(names))),
            Hint::Dict(of) => Hint::Dict(Box::new(of.renamed(names))),
            Hint::Either(all) => Hint::Either(all.into_iter().map(|one| one.renamed(names)).collect()),
            other => other,
        }
    }

    /// The type of a value in an address, which can't be a model or a dict.
    pub fn in_address(self) -> Hint {
        match self {
            Hint::Model(_) | Hint::Dict(_) => Hint::Any,
            Hint::List(of) => Hint::List(Box::new(of.in_address())),
            Hint::Either(all) => Hint::either(all.into_iter().map(Hint::in_address)),
            other => other,
        }
    }
}

#[derive(PartialEq)]
pub struct Field {
    pub name: String,
    pub hint: Hint,
    pub required: bool,
}

/// The description's schemas, and the classes for those the routes use.
pub struct Types<'a> {
    schemas: BTreeMap<&'a str, &'a Value>,
    classes: HashMap<&'a str, String>,
    /// Every class name in use.
    taken: BTreeSet<String>,
    /// What a schema that isn't a model stands for: an enum, a list. None
    /// while it is being worked out.
    known: HashMap<(&'a str, bool), Option<Hint>>,
    waiting: Vec<&'a str>,
    seen: BTreeSet<&'a str>,
    /// Class name to fields: what a page receives until `send`, then what it
    /// sends, and after `finish` both.
    pub models: BTreeMap<String, Vec<Field>>,
    /// What a page receives, while `models` is what it sends.
    received: BTreeMap<String, Vec<Field>>,
    pub notes: BTreeSet<String>,
    /// Whether this is what a page sends. See `union` and `work`.
    sending: bool,
}

/// An object with named fields.
fn is_model(schema: &Value) -> bool {
    schema["properties"].as_object().is_some_and(|fields| !fields.is_empty())
        && (schema["type"].is_null() || schema["type"] == "object")
}

impl<'a> Types<'a> {
    pub fn new(description: &'a Value) -> Result<Types<'a>, String> {
        let schemas: BTreeMap<&str, &Value> = description["components"]["schemas"]
            .as_object()
            .map(|all| all.iter().map(|(name, schema)| (name.as_str(), schema)).collect())
            .unwrap_or_default();
        let mut classes: HashMap<&str, String> = HashMap::new();
        let mut taken: BTreeSet<String> = BTreeSet::new();
        // A model that keeps its own name goes first, so a new one beside it
        // that comes out the same doesn't take it.
        let models = || schemas.iter().filter(|(_, schema)| is_model(schema)).map(|(name, _)| *name);
        for keeps in [true, false] {
            for model in models().filter(|model| (names::class(model) == *model) == keeps) {
                let mut class = names::class(model);
                // `Item-Output` beside another model called `Item`.
                if taken.contains(&class) && model.ends_with(names::OUTPUT) {
                    class.push_str("Output");
                }
                if taken.contains(&class) {
                    class = format!("{class}{}", names::mark(model));
                }
                if !taken.insert(class.clone()) {
                    return Err(format!("two models would have the name `{class}`: rename {} in the backend", shown(model)));
                }
                classes.insert(model, class);
            }
        }
        Ok(Types {
            schemas,
            classes,
            taken,
            known: HashMap::new(),
            waiting: Vec::new(),
            seen: BTreeSet::new(),
            models: BTreeMap::new(),
            received: BTreeMap::new(),
            notes: BTreeSet::new(),
            sending: false,
        })
    }

    /// The types so far are of what a page receives. Those from here on are
    /// of what it sends.
    pub fn send(&mut self) -> Result<(), String> {
        self.work()?;
        self.received = std::mem::take(&mut self.models);
        self.seen.clear();
        self.sending = true;
        Ok(())
    }

    /// Every type is known. One that a page both receives and sends, and
    /// that isn't the same each way, becomes two. Gives the names of the
    /// second ones: `Product` to `ProductInput`.
    pub fn finish(&mut self) -> Result<HashMap<String, String>, String> {
        self.work()?;
        let mut waiting: Vec<&str> = Vec::new();
        let mut users: HashMap<String, Vec<&str>> = HashMap::new();
        for (name, sent) in &self.models {
            let Some(received) = self.received.get(name) else { continue };
            if sent != received {
                waiting.push(name);
            }
            for field in sent {
                field.hint.each_model(&mut |model| users.entry(model.to_string()).or_default().push(name));
            }
        }
        // One that holds such a model isn't the same each way either.
        let mut differ: BTreeSet<&str> = BTreeSet::new();
        while let Some(name) = waiting.pop() {
            if differ.insert(name) {
                waiting.extend(users.get(name).into_iter().flatten());
            }
        }
        let mut names = HashMap::new();
        for name in differ {
            let mut input = format!("{name}Input");
            if self.taken.contains(&input) {
                input = format!("{input}{}", names::mark(name));
            }
            if !self.taken.insert(input.clone()) {
                return Err(format!("two models would have the name `{input}`: rename {} in the backend", shown(name)));
            }
            names.insert(name.to_string(), input);
        }
        for (name, fields) in std::mem::replace(&mut self.models, std::mem::take(&mut self.received)) {
            let fields = fields.into_iter().map(|field| Field { hint: field.hint.renamed(&names), ..field }).collect();
            self.models.insert(names.get(&name).cloned().unwrap_or(name), fields);
        }
        Ok(names)
    }

    /// The type a schema describes. A model it uses waits for `work`.
    pub fn hint(&mut self, schema: &'a Value) -> Result<Hint, String> {
        self.at(schema, 0)
    }

    /// Work out the fields of the models used so far, and of those they use.
    ///
    /// A field with a default isn't in `required`, though the backend always
    /// sends it: what may be missing there is what a page may leave out. So
    /// in what a page receives, having a default is as good as being
    /// required. Only that there is one is looked at. Its value may be a
    /// secret, and goes nowhere. FastAPI leaves a default of `None` out, so
    /// a field that isn't required and may be `None` has that one.
    fn work(&mut self) -> Result<(), String> {
        while let Some(model) = self.waiting.pop() {
            let schema = self.schemas[model];
            if schema["properties"].as_object().is_some_and(|fields| fields.len() > MOST_FIELDS) {
                return Err(format!("the model {} has more than {MOST_FIELDS} fields", shown(model)));
            }
            if self.models.len() >= MOST_MODELS && !self.models.contains_key(&self.classes[model]) {
                return Err(format!("its routes use more than {MOST_MODELS} models"));
            }
            // Each with its place. Looked up, not searched for: a model may
            // have any number of fields.
            let mut required: HashMap<&str, usize> = HashMap::new();
            for (i, name) in schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str).enumerate() {
                required.entry(name).or_insert(i);
            }
            let mut fields = Vec::new();
            for (name, schema) in schema["properties"].as_object().into_iter().flatten() {
                if name == "__proto__" {
                    self.notes.insert(format!("{} has a field `__proto__`, which a page can't use", shown(model)));
                    continue;
                }
                let hint = self.hint(schema)?;
                let always_sent = !self.sending && (schema.get("default").is_some() || hint.may_be_nothing());
                fields.push(Field { name: name.clone(), hint, required: always_sent || required.contains_key(name.as_str()) });
            }
            // `required` has them in the order the backend wrote them, which
            // a saved file with sorted keys has lost everywhere else.
            fields.sort_by_cached_key(|field| {
                (required.get(field.name.as_str()).copied().unwrap_or(usize::MAX), field.name.clone())
            });
            self.models.insert(self.classes[model].clone(), fields);
        }
        Ok(())
    }

    fn at(&mut self, schema: &'a Value, depth: usize) -> Result<Hint, String> {
        if depth > DEEPEST {
            return Err(format!("its types are nested more than {DEEPEST} deep"));
        }
        let hint = self.whole(schema, depth)?;
        if hint.parts() > LARGEST {
            self.notes.insert("a type was too long to write, so it is `Any`".to_string());
            return Ok(Hint::Any);
        }
        Ok(hint)
    }

    fn whole(&mut self, schema: &'a Value, depth: usize) -> Result<Hint, String> {
        if let Some(target) = schema.get("$ref") {
            return self.referred(target, depth);
        }
        for key in ["anyOf", "oneOf"] {
            if let Some(all) = schema[key].as_array() {
                return self.union(all, depth);
            }
        }
        if let Some([one]) = schema["allOf"].as_array().map(Vec::as_slice) {
            return self.at(one, depth + 1);
        }
        let hint = match &schema["type"] {
            Value::String(kind) => self.typed(kind, schema, depth)?,
            Value::Array(kinds) => {
                let mut all = Vec::new();
                for kind in kinds.iter().filter_map(Value::as_str) {
                    all.push(self.typed(kind, schema, depth)?);
                }
                Hint::either(all)
            }
            _ => {
                let values = schema["enum"].as_array().map(Vec::as_slice);
                let one = schema.get("const").map(std::slice::from_ref);
                Hint::either(values.or(one).into_iter().flatten().map(|value| match value {
                    Value::Null => Hint::Nothing,
                    Value::Bool(_) => Hint::Bool,
                    Value::Number(n) if n.is_f64() => Hint::Float,
                    Value::Number(_) => Hint::Int,
                    Value::String(_) => Hint::Str,
                    _ => Hint::Any,
                }))
            }
        };
        Ok(if schema["nullable"] == true { hint.or_nothing() } else { hint })
    }

    fn typed(&mut self, kind: &str, schema: &'a Value, depth: usize) -> Result<Hint, String> {
        Ok(match kind {
            "string" => Hint::Str,
            "integer" => Hint::Int,
            "number" => Hint::Float,
            "boolean" => Hint::Bool,
            "null" => Hint::Nothing,
            "array" => {
                let of = match (schema["prefixItems"].as_array(), schema.get("items")) {
                    (Some(each), _) => self.union(each, depth)?,
                    (None, Some(items)) => self.at(items, depth + 1)?,
                    (None, None) => Hint::Any,
                };
                Hint::List(Box::new(of))
            }
            "object" => Hint::Dict(Box::new(match schema.get("additionalProperties") {
                Some(of @ Value::Object(_)) if schema["properties"].is_null() => self.at(of, depth + 1)?,
                _ => Hint::Any,
            })),
            _ => Hint::Any,
        })
    }

    /// A `Decimal` comes back as text, and FastAPI says it takes a number or
    /// text. A page should send text: a number would lose digits.
    fn union(&mut self, all: &'a [Value], depth: usize) -> Result<Hint, String> {
        let mut hints = Vec::new();
        for one in all {
            hints.push(self.at(one, depth + 1)?);
        }
        if self.sending && hints.contains(&Hint::Float) && hints.contains(&Hint::Str) {
            hints.retain(|hint| *hint != Hint::Float);
        }
        Ok(Hint::either(hints))
    }

    /// `#/components/schemas/Name`, and nothing else: never another file,
    /// never an address.
    fn referred(&mut self, target: &Value, depth: usize) -> Result<Hint, String> {
        let text = target.as_str().unwrap_or_default();
        let name = text
            .strip_prefix("#/components/schemas/")
            .ok_or_else(|| {
                format!("it refers to {}. Only a model in the same description can be used", shown(text))
            })?
            .replace("~1", "/")
            .replace("~0", "~");
        let Some((&name, &schema)) = self.schemas.get_key_value(name.as_str()) else {
            return Err(format!("it refers to the model {}, which isn't in it", shown(&name)));
        };
        if let Some(class) = self.classes.get(name) {
            if self.seen.insert(name) {
                self.waiting.push(name);
            }
            return Ok(Hint::Model(class.clone()));
        }
        match self.known.get(&(name, self.sending)) {
            Some(Some(hint)) => return Ok(hint.clone()),
            // It contains itself with no model between, as JSON's own type does.
            Some(None) => return Ok(Hint::Any),
            None => {}
        }
        self.known.insert((name, self.sending), None);
        let hint = self.at(schema, depth + 1)?;
        self.known.insert((name, self.sending), Some(hint.clone()));
        Ok(hint)
    }
}
