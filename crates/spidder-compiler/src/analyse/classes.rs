//! Classes at the top of a file: plain classes, with `__init__`, methods,
//! properties, class attributes and one base class; `@dataclass` records,
//! which may have methods too; `Enum`s; `TypedDict`s; and error classes,
//! `class NotFound(LookupError): pass`.
//!
//! Python's objects change in place, and spidder's live values must not:
//! a component would not see the change. So an object follows the rule a
//! helper's lists and dicts follow. A method that sets an attribute of
//! `self`, or calls one that does, *changes* its object, and may be called
//! only on an object the function made itself (`stack = Stack()`) or on
//! `self`. A method may change an attribute in place, `self.items.append(x)`,
//! only when every value the class gives that attribute is a new one, so it
//! is never a list a caller still holds.

use std::sync::Arc;

use super::statements::Made;
use super::*;
use crate::ir::{ClassDef, ClassKind, MethodDef, MethodForm};

/// What kind of class it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    /// `class Stack:`, with `__init__` and methods.
    Plain,
    /// `@dataclass class Todo:`, of fields.
    Record,
    /// `class Color(Enum):`, of members.
    Enum,
    /// `class Todo(TypedDict):`, a dict with these keys.
    TypedDict,
    /// `class NotFound(LookupError): pass`.
    Error,
}

/// How a method is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MethodKind {
    /// On an instance, `self` first.
    Instance,
    /// `@staticmethod`.
    Static,
    /// `@classmethod`, `cls` first.
    Class,
    /// `@property`: read as an attribute.
    Property,
}

/// One method of a class.
pub(super) struct Method {
    pub(super) name: String,
    pub(super) kind: MethodKind,
    /// Its parameters after `self` or `cls`.
    pub(super) params: Vec<Param>,
    /// Whether it changes `self`.
    pub(super) changes: bool,
    /// The methods it calls on `self`, which a subclass may override.
    pub(super) calls: Vec<String>,
}

/// What a class is, as calls, attribute reads and subclasses need it.
pub(super) struct ClassInfo {
    /// Its name where it is defined, which an imported class keeps.
    pub(super) name: String,
    pub(super) form: Form,
    pub(super) frozen: bool,
    /// `@dataclass(order=True)`: compared by its fields, in order.
    pub(super) order: bool,
    /// A `NamedTuple`: a frozen record that is a tuple of its fields too.
    pub(super) tuple: bool,
    pub(super) base: Option<Arc<ClassInfo>>,
    /// An error class's parent: a builtin error, or another error class.
    pub(super) parent_error: Option<String>,
    /// A record's fields, its base's first; a TypedDict's keys; an Enum's members.
    pub(super) fields: Vec<String>,
    /// Its own methods, not its base's.
    pub(super) methods: Vec<Method>,
    /// Its own class attributes.
    pub(super) class_attrs: Vec<String>,
    /// Attributes every value of which the class, or its base, gives is
    /// new, and what each holds.
    pub(super) fresh: Vec<(String, Made)>,
    /// Attributes given a value that may be a caller's (or values of two
    /// kinds): where, when it is in this file and class, and whether it is
    /// two kinds.
    pub(super) shared: Vec<(String, Option<TextSize>, bool)>,
    /// Attributes its methods, or its base's, change in place.
    pub(super) changed: Vec<String>,
    /// Methods it inherits that change its objects, though not its base's:
    /// they call a method it overrides with one that changes.
    pub(super) inherited_changes: Vec<String>,
    /// Methods still abstract: such a class cannot be made.
    pub(super) abstracts: Vec<String>,
    /// Attributes its methods set on `self`, its base's too.
    pub(super) attrs: Vec<String>,
    /// What a call to the class takes: `__init__`'s parameters, or a
    /// record's fields.
    pub(super) init: Vec<Param>,
    /// Properties with a `@name.setter`.
    pub(super) setters: Vec<String>,
    /// The keys of a TypedDict that must be given: every one, but those of a
    /// class with `total=False` and those marked `NotRequired`.
    pub(super) required: Vec<String>,
}

impl ClassInfo {
    /// A method of the class or of a class it inherits from.
    pub(super) fn method(&self, name: &str) -> Option<&Method> {
        self.methods.iter().find(|method| method.name == name).or_else(|| self.base.as_ref()?.method(name))
    }

    /// Whether its method of this name, its own or inherited, changes the object.
    pub(super) fn method_changes(&self, name: &str) -> bool {
        match self.methods.iter().find(|method| method.name == name) {
            Some(own) => own.changes,
            None => self.inherited_changes.iter().any(|known| known == name) || self.base.as_ref().is_some_and(|base| base.method_changes(name)),
        }
    }

    /// A class attribute of the class or of one it inherits from.
    pub(super) fn class_attr(&self, name: &str) -> bool {
        self.class_attrs.iter().any(|attr| attr == name) || self.base.as_ref().is_some_and(|base| base.class_attr(name))
    }

    /// What an attribute changed in place holds, if the class keeps it new.
    pub(super) fn fresh_attr(&self, name: &str) -> Option<Made> {
        self.fresh.iter().find(|(attr, _)| attr == name).map(|(_, made)| *made)
    }

    /// Whether an object of the class surely has this attribute: one its
    /// methods set, a field, a property or a class attribute.
    pub(super) fn has_attr(&self, name: &str) -> bool {
        self.fields.iter().any(|field| field == name)
            || self.attrs.iter().any(|attr| attr == name)
            || self.class_attr(name)
            || self.method(name).is_some_and(|method| method.kind == MethodKind::Property)
    }

    /// Whether the class is `ancestor` or inherits from it.
    pub(super) fn is_a(&self, ancestor: &str) -> bool {
        self.name == ancestor || self.base.as_ref().is_some_and(|base| base.is_a(ancestor))
    }

    /// Whether it is a record of fields only, as `@dataclass` was before
    /// classes had methods: no methods, class attributes or base, neither
    /// ordered nor frozen (which makes it hashable).
    pub(super) fn plain_record(&self) -> bool {
        self.form == Form::Record
            && self.methods.is_empty()
            && self.class_attrs.is_empty()
            && self.base.is_none()
            && !self.order
            && !self.frozen
            && !self.tuple
    }

    /// A TypedDict with no keys yet.
    fn typed_dict(name: &str) -> Self {
        Self {
            name: name.to_string(),
            form: Form::TypedDict,
            frozen: false,
            order: false,
            tuple: false,
            base: None,
            parent_error: None,
            fields: Vec::new(),
            methods: Vec::new(),
            class_attrs: Vec::new(),
            fresh: Vec::new(),
            shared: Vec::new(),
            changed: Vec::new(),
            inherited_changes: Vec::new(),
            abstracts: Vec::new(),
            attrs: Vec::new(),
            init: Vec::new(),
            setters: Vec::new(),
            required: Vec::new(),
        }
    }

    /// A key of a TypedDict. One its base has too takes the place of the base's.
    pub(super) fn add_key(&mut self, key: &str, required: bool) {
        self.required.retain(|other| other != key);
        if required {
            self.required.push(key.to_string());
        }
        if !self.fields.iter().any(|field| field == key) {
            self.fields.push(key.to_string());
        }
    }

    /// What a named tuple has beside its fields: `_replace(**changes)`,
    /// `_asdict()`, `_make(iterable)` and `_fields`, which the runtime's
    /// `pyNamedTuple` gives it.
    pub(super) fn add_tuple_parts(&mut self) {
        let param = |name: &str, default: Option<Expr>, keyword_only: bool| Param {
            name: name.to_string(),
            role: PropRole::Value,
            kind: Kind::Unknown,
            arity: None,
            hint: None,
            default,
            keyword_only,
            collects: Collects::One,
        };
        let changes = self.fields.iter().map(|field| param(field, Some(Expr::None), true)).collect();
        for (name, kind, params) in [
            ("_replace", MethodKind::Instance, changes),
            ("_asdict", MethodKind::Instance, Vec::new()),
            ("_make", MethodKind::Class, vec![param("iterable", None, false)]),
        ] {
            self.methods.push(Method { name: name.to_string(), kind, params, changes: false, calls: Vec::new() });
        }
        self.class_attrs.push("_fields".to_string());
    }
}

/// A class at the top of a file, read but not yet set beside the classes
/// above it.
pub(super) struct ClassTop<'s> {
    pub(super) class: &'s ast::StmtClassDef,
    /// `@dataclass`, with `frozen=True` and `order=True` if given.
    pub(super) dataclass: Option<(bool, bool)>,
    /// The one base class, as written.
    pub(super) base: Option<&'s PyExpr>,
    /// `class Movie(TypedDict, total=False)`.
    pub(super) total: bool,
    /// `name: annotation` and `name: annotation = value`.
    pub(super) annotated: Vec<Annotated<'s>>,
    /// `NAME = value`.
    pub(super) assigned: Vec<(String, &'s PyExpr, TextSize)>,
    pub(super) methods: Vec<MethodTop<'s>>,
}

pub(super) struct Annotated<'s> {
    pub(super) name: String,
    pub(super) annotation: &'s PyExpr,
    pub(super) value: Option<&'s PyExpr>,
    pub(super) at: TextSize,
}

pub(super) struct MethodTop<'s> {
    pub(super) func: &'s ast::StmtFunctionDef,
    pub(super) kind: MethodKind,
    /// A property's `@name.setter`.
    pub(super) setter: Option<&'s ast::StmtFunctionDef>,
    pub(super) abstract_: bool,
}

/// What the class's code needs worked out: a record's defaults, class
/// attributes, an Enum's members, in order.
#[derive(Debug, Clone, Default)]
pub(super) struct ClassValues {
    pub(super) defaults: Vec<(String, Expr)>,
    pub(super) attrs: Vec<(String, Expr)>,
    pub(super) members: Vec<(String, Expr)>,
}

fn fail<T>(problem: impl Into<String>, at: TextSize) -> Result<T, CompileError> {
    Err(CompileError::new(ErrorKind::RecordClass { problem: problem.into() }, at))
}

/// Names a JavaScript class keeps for itself, which an attribute or method
/// of a Python class cannot have.
const RESERVED: &[&str] = &["constructor", "prototype", "__proto__", "then"];

/// Read a top-level class. Whether its base is one of the app's classes is
/// decided later, beside the classes above it.
pub(super) fn parse(class: &ast::StmtClassDef) -> Result<ClassTop<'_>, CompileError> {
    let start = class.name.range().start();
    let mut dataclass = None;
    let named = |expr: &PyExpr, wanted: &str| match expr {
        PyExpr::Name(name) => name.id.as_str() == wanted,
        PyExpr::Attribute(attribute) => attribute.attr.as_str() == wanted,
        _ => false,
    };
    match class.decorator_list.as_slice() {
        [] => {}
        [decorator] if named(&decorator.expression, "dataclass") => dataclass = Some((false, false)),
        [decorator] => match &decorator.expression {
            PyExpr::Call(call) if named(&call.func, "dataclass") => {
                if !call.arguments.args.is_empty() {
                    return fail("`@dataclass` takes `frozen=True` or `order=True`", call.range().start());
                }
                let (mut frozen, mut order) = (false, false);
                for keyword in &call.arguments.keywords {
                    let PyExpr::BooleanLiteral(flag) = &keyword.value else {
                        return fail("`@dataclass` takes `frozen=True` or `order=True`", keyword.range().start());
                    };
                    match keyword.arg.as_ref().map(|arg| arg.as_str()) {
                        Some("frozen") => frozen = flag.value,
                        Some("order") => order = flag.value,
                        _ => {
                            return fail(
                                "`@dataclass` takes `frozen=True` or `order=True`: other options are not supported yet",
                                keyword.range().start(),
                            );
                        }
                    }
                }
                dataclass = Some((frozen, order));
            }
            _ => return fail("takes no decorator but `@dataclass`", start),
        },
        _ => return fail("takes one decorator, `@dataclass`", start),
    }

    let mut base = None;
    let mut total = true;
    if let Some(arguments) = &class.arguments {
        match arguments.args.as_ref() {
            [] => {}
            [one] => base = Some(one),
            [_, second, ..] => return fail("inherits from one class at most", second.range().start()),
        }
        for keyword in arguments.keywords.iter() {
            match (keyword.arg.as_ref().map(|arg| arg.as_str()), &keyword.value) {
                (Some("total"), PyExpr::BooleanLiteral(flag)) => total = flag.value,
                _ => return fail("takes no keyword but a TypedDict's `total=False`", keyword.range().start()),
            }
        }
    }
    // `class Shape(object)` and `class Shape(ABC)` have no base of the app's.
    if base.is_some_and(|base| named(base, "object") || named(base, "ABC")) {
        base = None;
    }

    let mut top = ClassTop { class, dataclass, base, total, annotated: Vec::new(), assigned: Vec::new(), methods: Vec::new() };
    for (index, stmt) in class.body.iter().enumerate() {
        let at = stmt.range().start();
        match stmt {
            Stmt::Expr(expr) if index == 0 && matches!(expr.value.as_ref(), PyExpr::StringLiteral(_)) => {}
            Stmt::Expr(expr) if matches!(expr.value.as_ref(), PyExpr::EllipsisLiteral(_)) => {}
            Stmt::Pass(_) => {}
            Stmt::AnnAssign(assign) => {
                let PyExpr::Name(name) = assign.target.as_ref() else {
                    return fail("annotates names only: `text: str`", at);
                };
                let name = name.id.to_string();
                reserved(&name, at)?;
                top.annotated.push(Annotated { name, annotation: &assign.annotation, value: assign.value.as_deref(), at });
            }
            Stmt::Assign(assign) => {
                let [PyExpr::Name(name)] = assign.targets.as_slice() else {
                    return fail("sets one name at a time in its body: `LIMIT = 10`", at);
                };
                let name = name.id.to_string();
                reserved(&name, at)?;
                top.assigned.push((name, &assign.value, at));
            }
            Stmt::FunctionDef(func) => method(func, &mut top.methods)?,
            Stmt::ClassDef(_) => return fail("cannot hold another class: define it at the top of the file", at),
            _ => return fail("holds fields, class attributes and methods only", at),
        }
    }
    Ok(top)
}

/// `Order = TypedDict("Order", {"id": int, "unit-price": int}, total=False)`:
/// a TypedDict written as a call, for keys a class can't have, such as
/// `class` or one with a `-`.
pub(super) fn functional_typed_dict(name: &str, call: &ast::ExprCall) -> Result<Arc<ClassInfo>, CompileError> {
    let bad = |problem: String, at: TextSize| CompileError::new(ErrorKind::ClassUse { problem }, at);
    let shape = || format!("`TypedDict()` takes the class's name and a dict of its keys: `{name} = TypedDict(\"{name}\", {{\"id\": int}})`");
    let [typename, keys] = call.arguments.args.as_ref() else {
        return Err(bad(shape(), call.range().start()));
    };
    if !matches!(typename, PyExpr::StringLiteral(text) if text.value.to_str() == name) {
        return Err(bad(format!("`TypedDict()`'s first argument is the name it is given here, `\"{name}\"`"), typename.range().start()));
    }
    let PyExpr::Dict(keys) = keys else {
        return Err(bad(shape(), keys.range().start()));
    };
    let mut total = true;
    for keyword in &call.arguments.keywords {
        match (keyword.arg.as_ref().map(|arg| arg.as_str()), &keyword.value) {
            (Some("total"), PyExpr::BooleanLiteral(flag)) => total = flag.value,
            _ => return Err(bad("`TypedDict()` takes no keyword but `total=False`".into(), keyword.range().start())),
        }
    }
    let mut info = ClassInfo::typed_dict(name);
    for item in &keys.items {
        let Some(PyExpr::StringLiteral(key)) = &item.key else {
            let at = item.key.as_ref().map_or(item.value.range().start(), |key| key.range().start());
            return Err(bad("`TypedDict()` takes its keys as strs written out: `{\"id\": int}`".into(), at));
        };
        let (key, at) = (key.value.to_str(), key.range().start());
        if key == "__proto__" {
            return Err(bad("a TypedDict cannot have a key named `__proto__`: JavaScript keeps that name".into(), at));
        }
        if info.fields.iter().any(|field| field == key) {
            return Err(bad(format!("`TypedDict()` names the key {key:?} twice"), at));
        }
        info.add_key(key, must_be_given(&item.value).unwrap_or(total));
    }
    Ok(Arc::new(info))
}

/// What a TypedDict's key says of itself: `NotRequired[str]` may be left out,
/// `Required[str]` may not. `None` leaves it to the class's `total`.
fn must_be_given(annotation: &PyExpr) -> Option<bool> {
    let PyExpr::Subscript(subscript) = annotation else { return None };
    let marker = match subscript.value.as_ref() {
        PyExpr::Name(name) => name.id.as_str(),
        PyExpr::Attribute(attribute) => attribute.attr.as_str(),
        _ => return None,
    };
    match marker {
        "NotRequired" => Some(false),
        "Required" => Some(true),
        // `Annotated[NotRequired[str], "a note"]`, `ReadOnly[NotRequired[str]]`.
        "Annotated" => match subscript.slice.as_ref() {
            PyExpr::Tuple(parts) => parts.elts.first().and_then(must_be_given),
            _ => None,
        },
        "ReadOnly" => must_be_given(&subscript.slice),
        _ => None,
    }
}

fn reserved(name: &str, at: TextSize) -> Result<(), CompileError> {
    if RESERVED.contains(&name) {
        return fail(format!("cannot have an attribute or method named `{name}`: JavaScript keeps that name"), at);
    }
    Ok(())
}

/// One `def` in a class body, by its decorators.
fn method<'s>(func: &'s ast::StmtFunctionDef, methods: &mut Vec<MethodTop<'s>>) -> Result<(), CompileError> {
    let at = func.range().start();
    if func.is_async {
        return fail("cannot have an `async def` method", at);
    }
    reserved(func.name.as_str(), at)?;
    let mut kind = MethodKind::Instance;
    let mut abstract_ = false;
    for decorator in &func.decorator_list {
        match &decorator.expression {
            PyExpr::Name(name) => match name.id.as_str() {
                "staticmethod" => kind = MethodKind::Static,
                "classmethod" => kind = MethodKind::Class,
                "property" => kind = MethodKind::Property,
                "abstractmethod" => abstract_ = true,
                other => return fail(format!("method takes no decorator `@{other}`: only `@staticmethod`, `@classmethod`, `@property` and `@abstractmethod`"), decorator.range().start()),
            },
            // `@total.setter`, after `@property def total(self)`.
            PyExpr::Attribute(attribute) if attribute.attr.as_str() == "setter" => {
                let PyExpr::Name(property) = attribute.value.as_ref() else {
                    return fail("`@x.setter` names a property of this class", decorator.range().start());
                };
                let Some(found) = methods
                    .iter_mut()
                    .find(|method| method.func.name.as_str() == property.id.as_str() && method.kind == MethodKind::Property)
                else {
                    return fail(format!("has no property `{}` above this setter", property.id), decorator.range().start());
                };
                if func.name.as_str() != property.id.as_str() {
                    return fail(format!("`@{}.setter` must be a method named `{}`", property.id, property.id), at);
                }
                found.setter = Some(func);
                return Ok(());
            }
            PyExpr::Attribute(attribute) if attribute.attr.as_str() == "abstractmethod" => abstract_ = true,
            _ => return fail("method takes `@staticmethod`, `@classmethod`, `@property` or `@abstractmethod`", decorator.range().start()),
        }
    }
    if methods.iter().any(|method| method.func.name == func.name) {
        return fail(format!("defines `{}` twice", func.name), at);
    }
    // `self` or `cls` comes first.
    let parameters = &func.parameters;
    let first = parameters.posonlyargs.first().or_else(|| parameters.args.first());
    if kind != MethodKind::Static && first.is_none() {
        return fail(format!("method `{}` takes `self` first", func.name), at);
    }
    methods.push(MethodTop { func, kind, setter: None, abstract_ });
    Ok(())
}

/// The first parameter of a method: `self` or `cls`.
pub(super) fn first_param(func: &ast::StmtFunctionDef) -> Option<&str> {
    let parameters = &func.parameters;
    parameters.posonlyargs.first().or_else(|| parameters.args.first()).map(|param| param.parameter.name.as_str())
}

/// What the class's base is, as written.
enum Base<'i> {
    None,
    Enum,
    TypedDict,
    NamedTuple,
    Error(String),
    Class(&'i Signature),
}

impl<'a> Analyser<'a> {
    /// The class `name` names here, unless a local hides it.
    pub(super) fn class_named(&self, name: &str) -> Option<&'a Arc<ClassInfo>> {
        if self.local(name).is_some() || self.current.is_some_and(|current| current.param(name).is_some()) {
            return None;
        }
        self.definition(name)?.class.as_ref()
    }

    /// Whether a method of this name changes its object, in any class this
    /// file knows: a call on a value of unknown class may reach it.
    pub(super) fn changes_by_name(&self, method: &str) -> bool {
        self.components.iter().filter_map(|signature| signature.class.as_ref()).any(|class| class.method_changes(method))
    }

    /// Set a class beside the classes above it: its form, base, fields,
    /// methods and what each changes. Returns what it is, the parameters a
    /// call to it takes, and the values its code needs.
    pub(super) fn resolve_class(&self, top: &ClassTop) -> Result<(Arc<ClassInfo>, Vec<Param>, ClassValues), CompileError> {
        let class = top.class;
        let name = class.name.to_string();
        let start = class.name.range().start();
        let base = match top.base {
            None => Base::None,
            Some(written) => {
                let (id, at) = match written {
                    PyExpr::Name(name) => (name.id.to_string(), name.range().start()),
                    PyExpr::Attribute(attribute) => (attribute.attr.to_string(), attribute.range().start()),
                    other => return fail("inherits from a class by its name", other.range().start()),
                };
                match self.definition(&id) {
                    Some(signature) if signature.class.is_some() => Base::Class(signature),
                    Some(_) => return fail(format!("inherits from `{id}`, which is not a class"), at),
                    None => match id.as_str() {
                        "Enum" => Base::Enum,
                        "TypedDict" => Base::TypedDict,
                        name if super::statements::ERRORS.contains(&name) => Base::Error(id),
                        "IntEnum" | "StrEnum" | "Flag" | "IntFlag" => {
                            return fail(format!("cannot inherit from `{id}` yet: use `Enum`, and `.value` for the value"), at);
                        }
                        "NamedTuple" => Base::NamedTuple,
                        "Protocol" | "Generic" => return fail(format!("cannot inherit from `{id}`: leave it out, spidder does not check types"), at),
                        _ => return fail(format!("inherits from `{id}`, which spidder does not know: inherit from a class of the app, `Enum`, `TypedDict` or an error"), at),
                    },
                }
            }
        };
        let base_info = match &base {
            Base::Class(signature) => signature.class.clone(),
            _ => None,
        };
        let form = match (&base, top.dataclass) {
            (Base::None, Some(_)) => Form::Record,
            (Base::None, None) => Form::Plain,
            (Base::Enum, None) => Form::Enum,
            (Base::TypedDict, None) => Form::TypedDict,
            (Base::Error(_), None) => Form::Error,
            (Base::NamedTuple, None) => Form::Record,
            (Base::Class(_), _) if base_info.as_ref().is_some_and(|base| base.tuple) => {
                return fail("cannot inherit from a NamedTuple: give the class every field itself", start);
            }
            (Base::Class(_), dataclass) => {
                let inherited = base_info.as_ref().expect("a class").form;
                match (inherited, dataclass.is_some()) {
                    (Form::Record, true) => Form::Record,
                    (Form::Plain, false) => Form::Plain,
                    (Form::TypedDict, false) => Form::TypedDict,
                    (Form::Error, false) => Form::Error,
                    (Form::Record, false) => return fail("inheriting from a `@dataclass` must be a `@dataclass` too", start),
                    (Form::Plain, true) => return fail("that is a `@dataclass` must inherit from a `@dataclass`", start),
                    (Form::Enum, _) => return fail("cannot inherit from an Enum, as in Python", start),
                    (_, true) => return fail("that is a `@dataclass` must inherit from a `@dataclass`", start),
                }
            }
            (Base::NamedTuple, Some(_)) => return fail("that is a NamedTuple is not a `@dataclass` too: leave `@dataclass` out", start),
            (_, Some(_)) => return fail("that is a `@dataclass` cannot also inherit from `Enum`, `TypedDict` or an error", start),
        };
        if !top.total && form != Form::TypedDict {
            return fail("takes `total=False` only as a TypedDict", start);
        }
        let mut info = ClassInfo {
            name: name.clone(),
            form,
            frozen: top.dataclass.is_some_and(|(frozen, _)| frozen)
                || base_info.as_ref().is_some_and(|base| base.frozen)
                || matches!(base, Base::NamedTuple),
            order: top.dataclass.is_some_and(|(_, order)| order) || matches!(base, Base::NamedTuple),
            tuple: matches!(base, Base::NamedTuple),
            base: base_info.clone(),
            parent_error: match &base {
                Base::Error(error) => Some(error.clone()),
                Base::Class(_) if form == Form::Error => base_info.as_ref().map(|base| base.name.clone()),
                _ => None,
            },
            fields: base_info.as_ref().map(|base| base.fields.clone()).unwrap_or_default(),
            methods: Vec::new(),
            class_attrs: Vec::new(),
            fresh: base_info.as_ref().map(|base| base.fresh.clone()).unwrap_or_default(),
            // Where the base gave them is in its own class, perhaps its own file.
            shared: base_info
                .as_ref()
                .map(|base| base.shared.iter().map(|(attr, _, kinds)| (attr.clone(), None, *kinds)).collect())
                .unwrap_or_default(),
            changed: base_info.as_ref().map(|base| base.changed.clone()).unwrap_or_default(),
            inherited_changes: Vec::new(),
            abstracts: base_info.as_ref().map(|base| base.abstracts.clone()).unwrap_or_default(),
            attrs: base_info.as_ref().map(|base| base.attrs.clone()).unwrap_or_default(),
            init: Vec::new(),
            setters: {
                let mut setters = base_info.as_ref().map(|base| base.setters.clone()).unwrap_or_default();
                setters.extend(top.methods.iter().filter(|method| method.setter.is_some()).map(|method| method.func.name.to_string()));
                setters
            },
            required: base_info.as_ref().map(|base| base.required.clone()).unwrap_or_default(),
        };
        let mut values = ClassValues::default();
        let mut params: Vec<Param> = Vec::new();
        match form {
            Form::Error => {
                if let Some(extra) = top.annotated.first().map(|a| a.at).or(top.assigned.first().map(|a| a.2)).or(top.methods.first().map(|m| m.func.range().start())) {
                    return fail("of errors holds a message only for now: `class NotFound(LookupError): pass`", extra);
                }
                return Ok((Arc::new(info), Vec::new(), values));
            }
            Form::TypedDict => {
                if let Some(method) = top.methods.first() {
                    return fail("that is a TypedDict cannot have methods: it is a dict", method.func.range().start());
                }
                if let Some((_, _, at)) = top.assigned.first() {
                    return fail("that is a TypedDict holds keys with types only: `title: str`", *at);
                }
                for field in &top.annotated {
                    if field.value.is_some() {
                        return fail("that is a TypedDict cannot give a key a default", field.at);
                    }
                    info.add_key(&field.name, must_be_given(field.annotation).unwrap_or(top.total));
                }
                return Ok((Arc::new(info), Vec::new(), values));
            }
            Form::Enum => {
                if let Some(field) = top.annotated.first() {
                    return fail("that is an Enum lists its members as `RED = \"red\"`", field.at);
                }
                let mut next_auto = 1;
                for (member, value, at) in &top.assigned {
                    if member.starts_with('_') {
                        return fail("that is an Enum has members whose names do not start with `_`", *at);
                    }
                    let value = match value {
                        PyExpr::Call(call)
                            if matches!(call.func.as_ref(), PyExpr::Name(f) if f.id.as_str() == "auto")
                                && call.arguments.is_empty() =>
                        {
                            Expr::Num(next_auto.to_string())
                        }
                        other => self.expr(other)?,
                    };
                    if let Expr::Num(number) = &value
                        && let Ok(number) = number.parse::<i64>()
                    {
                        next_auto = number + 1;
                    }
                    info.fields.push(member.clone());
                    values.members.push((member.clone(), value));
                }
                if values.members.is_empty() {
                    return fail("that is an Enum needs at least one member: `RED = \"red\"`", start);
                }
            }
            Form::Record => {
                for field in &top.annotated {
                    if is_class_var(field.annotation) {
                        let Some(value) = field.value else {
                            return fail(format!("class variable `{}` needs a value", field.name), field.at);
                        };
                        info.class_attrs.push(field.name.clone());
                        values.attrs.push((field.name.clone(), self.expr(value)?));
                        continue;
                    }
                    if field.name.starts_with("__") {
                        return fail(format!("cannot have a field named `{}`", field.name), field.at);
                    }
                    if info.fields.contains(&field.name) {
                        return fail(format!("redefines the field `{}` of the class it inherits from", field.name), field.at);
                    }
                    info.fields.push(field.name.clone());
                    let default = super::signature::field_default(&field.name, field.value)?;
                    if let Some(default) = default {
                        values.defaults.push((field.name.clone(), self.expr_default(default)?));
                    }
                }
            }
            Form::Plain => {
                for field in &top.annotated {
                    if let Some(value) = field.value {
                        info.class_attrs.push(field.name.clone());
                        values.attrs.push((field.name.clone(), self.expr(value)?));
                    }
                }
            }
        }
        if matches!(form, Form::Plain | Form::Record | Form::Enum) {
            for (attr, value, _) in &top.assigned {
                if form == Form::Enum {
                    continue;
                }
                info.class_attrs.push(attr.clone());
                values.attrs.push((attr.clone(), self.expr(value)?));
            }
        }

        // Methods: their parameters, then what each changes.
        for method in &top.methods {
            let func = method.func;
            let mut method_params = super::signature::helper_params(func, self)?;
            if method.kind != MethodKind::Static && !method_params.is_empty() {
                method_params.remove(0);
            }
            if method.kind == MethodKind::Property && !method_params.is_empty() {
                return fail(format!("property `{}` takes `self` only", func.name), func.range().start());
            }
            info.methods.push(Method {
                name: func.name.to_string(),
                kind: method.kind,
                params: method_params,
                changes: false,
                calls: Vec::new(),
            });
            info.abstracts.retain(|name| name != func.name.as_str());
            if method.abstract_ {
                info.abstracts.push(func.name.to_string());
            }
        }
        if form == Form::Record && info.methods.iter().any(|method| method.name == "__init__") {
            if info.tuple {
                return fail("that is a NamedTuple makes its own `__init__` from its fields", start);
            }
            return fail("that is a `@dataclass` makes its own `__init__`: set up the rest in `__post_init__(self)`", start);
        }
        if info.tuple {
            if let Some(method) = top.methods.iter().find(|method| method.func.name.as_str() == "__post_init__") {
                return fail("that is a NamedTuple has no `__post_init__`: it is made from its fields only", method.func.range().start());
            }
            info.add_tuple_parts();
        }
        self.changes(top, &mut info)?;

        // What a call to the class takes.
        params = match form {
            Form::Record => {
                let mut fields = Vec::new();
                let mut inherited: Vec<Param> = match &base {
                    Base::Class(signature) => signature.params.clone(),
                    _ => Vec::new(),
                };
                fields.append(&mut inherited);
                for field in &top.annotated {
                    if is_class_var(field.annotation) {
                        continue;
                    }
                    let default = values.defaults.iter().find(|(name, _)| *name == field.name).map(|(_, value)| value.clone());
                    if default.is_none() && fields.iter().any(|param: &Param| param.default.is_some()) {
                        return fail(
                            format!("field `{}` without a default follows one with a default, which Python does not allow", field.name),
                            field.at,
                        );
                    }
                    fields.push(Param {
                        name: field.name.clone(),
                        role: PropRole::Value,
                        kind: annotation_kind(field.annotation),
                        arity: None,
                        hint: None,
                        default,
                        keyword_only: false,
                        collects: Collects::One,
                    });
                }
                fields
            }
            Form::Plain => info.method("__init__").map(|init| init.params.clone()).unwrap_or_default(),
            _ => params,
        };
        info.init = params.clone();
        Ok((Arc::new(info), params, values))
    }

    /// `Point = namedtuple("Point", "x y", defaults=(0,))`: a class of a
    /// named tuple, as `class Point(NamedTuple)` makes one.
    pub(super) fn resolve_namedtuple(&self, name: &str, call: &ast::ExprCall) -> Result<(Arc<ClassInfo>, Vec<Param>, ClassValues), CompileError> {
        let at = call.range().start();
        let bad = |problem: String, at: TextSize| -> CompileError { CompileError::new(ErrorKind::ClassUse { problem }, at) };
        if self.library_function(call).is_none_or(|function| function.runtime != "pyNamedtuple") {
            return Err(bad("`namedtuple` comes from `collections`: `from collections import namedtuple`".into(), at));
        }
        let [typename, names] = call.arguments.args.as_ref() else {
            return Err(bad(format!("`namedtuple()` takes the class's name and its fields: `{name} = namedtuple(\"{name}\", \"x y\")`"), at));
        };
        match typename {
            PyExpr::StringLiteral(text) if text.value.to_str() == name => {}
            _ => return Err(bad(format!("`namedtuple()`'s first argument is the name it is given here, `\"{name}\"`"), typename.range().start())),
        }
        let words = |text: &str| -> Vec<String> { text.replace(',', " ").split_whitespace().map(str::to_string).collect() };
        let fields: Vec<(String, TextSize)> = match names {
            PyExpr::StringLiteral(text) => words(text.value.to_str()).into_iter().map(|field| (field, names.range().start())).collect(),
            PyExpr::List(ast::ExprList { elts, .. }) | PyExpr::Tuple(ast::ExprTuple { elts, .. }) => {
                let mut fields = Vec::new();
                for elt in elts {
                    let PyExpr::StringLiteral(text) = elt else {
                        return Err(bad("`namedtuple()` takes its fields as strs written out: `[\"x\", \"y\"]` or `\"x y\"`".into(), elt.range().start()));
                    };
                    fields.push((text.value.to_str().to_string(), elt.range().start()));
                }
                fields
            }
            other => return Err(bad("`namedtuple()` takes its fields as strs written out: `[\"x\", \"y\"]` or `\"x y\"`".into(), other.range().start())),
        };
        for (i, (field, at)) in fields.iter().enumerate() {
            let identifier = field.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_')
                && field.chars().all(|c| c.is_alphanumeric() || c == '_');
            if !identifier || matches!(
                    field.as_str(),
                    "False" | "None" | "True" | "and" | "as" | "assert" | "async" | "await" | "break" | "class" | "continue" | "def"
                        | "del" | "elif" | "else" | "except" | "finally" | "for" | "from" | "global" | "if" | "import" | "in" | "is"
                        | "lambda" | "nonlocal" | "not" | "or" | "pass" | "raise" | "return" | "try" | "while" | "with" | "yield"
                ) {
                return Err(bad(format!("`namedtuple()`'s field `{field}` is not a name Python allows"), *at));
            }
            if field.starts_with('_') {
                return Err(bad(format!("`namedtuple()`'s field `{field}` starts with `_`, which Python does not allow"), *at));
            }
            if fields[..i].iter().any(|(earlier, _)| earlier == field) {
                return Err(bad(format!("`namedtuple()` names the field `{field}` twice"), *at));
            }
            reserved(field, *at)?;
        }
        let mut defaults: Vec<Expr> = Vec::new();
        for keyword in &call.arguments.keywords {
            match (keyword.arg.as_ref().map(|arg| arg.as_str()), &keyword.value) {
                (Some("defaults"), PyExpr::List(ast::ExprList { elts, .. }) | PyExpr::Tuple(ast::ExprTuple { elts, .. })) => {
                    defaults = elts.iter().map(|elt| self.expr(elt)).collect::<Result<_, _>>()?;
                }
                _ => return Err(bad("`namedtuple()` takes `defaults=` only, written out: `defaults=(0,)`".into(), keyword.range().start())),
            }
        }
        if defaults.len() > fields.len() {
            return Err(bad("`namedtuple()` got more defaults than fields".into(), at));
        }
        let first_default = fields.len() - defaults.len();
        let mut values = ClassValues::default();
        let mut params = Vec::new();
        for (i, (field, _)) in fields.iter().enumerate() {
            let default = (i >= first_default).then(|| defaults[i - first_default].clone());
            if let Some(default) = &default {
                values.defaults.push((field.clone(), default.clone()));
            }
            params.push(Param {
                name: field.clone(),
                role: PropRole::Value,
                kind: Kind::Unknown,
                arity: None,
                hint: None,
                default,
                keyword_only: false,
                collects: Collects::One,
            });
        }
        let mut info = ClassInfo {
            name: name.to_string(),
            form: Form::Record,
            frozen: true,
            order: true,
            tuple: true,
            base: None,
            parent_error: None,
            fields: fields.into_iter().map(|(field, _)| field).collect(),
            methods: Vec::new(),
            class_attrs: Vec::new(),
            fresh: Vec::new(),
            shared: Vec::new(),
            changed: Vec::new(),
            inherited_changes: Vec::new(),
            abstracts: Vec::new(),
            attrs: Vec::new(),
            init: params.clone(),
            setters: Vec::new(),
            required: Vec::new(),
        };
        info.add_tuple_parts();
        Ok((Arc::new(info), params, values))
    }

    /// A field's default, worked out here.
    fn expr_default(&self, default: super::signature::FieldDefault) -> Result<Expr, CompileError> {
        use super::signature::FieldDefault;
        Ok(match default {
            FieldDefault::Value(value) => self.expr(value)?,
            FieldDefault::Factory("list") => Expr::List(Vec::new()),
            FieldDefault::Factory("dict") => Expr::Dict(Vec::new()),
            FieldDefault::Factory(other) => Expr::Call { function: other.to_string(), args: vec![Expr::List(Vec::new())] },
        })
    }

    /// Which methods change `self`, and which attributes are changed in
    /// place, so must always be given new values.
    fn changes(&self, top: &ClassTop, info: &mut ClassInfo) -> Result<(), CompileError> {
        let mut scans = Vec::new();
        for method in &top.methods {
            let self_name = if method.kind == MethodKind::Static { None } else { first_param(method.func) };
            let mut scan = Scan { self_name, ..Scan::default() };
            for stmt in &method.func.body {
                scan.stmt(stmt);
            }
            if let Some(setter) = method.setter {
                let mut setter_scan = Scan { self_name: first_param(setter), ..Scan::default() };
                for stmt in &setter.body {
                    setter_scan.stmt(stmt);
                }
                scan.assigned.extend(setter_scan.assigned);
                scan.in_place.extend(setter_scan.in_place);
                scan.attr_calls.extend(setter_scan.attr_calls);
                scan.calls.extend(setter_scan.calls);
            }
            scans.push((method, scan));
        }
        // `self.items.append(x)` changes `items` in place; so does a method of
        // any class that changes its object.
        for (_, scan) in &mut scans {
            let calls = std::mem::take(&mut scan.attr_calls);
            for (attr, method, at) in calls {
                if MUTATORS.contains(&method.as_str()) || self.changes_by_name(&method) {
                    scan.in_place.push((attr, at));
                }
            }
        }
        // A method changes `self` if it sets an attribute, or calls one that
        // does. So does a method it inherits that calls, on `self`, one it
        // overrides with a method that changes.
        let own = |name: &str| top.methods.iter().any(|method| method.func.name.as_str() == name);
        let base = info.base.clone();
        let base_changes = |name: &str| base.as_ref().is_some_and(|base| base.method_changes(name));
        let mut inherited: Vec<(String, Vec<String>)> = Vec::new();
        let mut ancestor = base.clone();
        while let Some(class) = ancestor {
            for method in &class.methods {
                if !own(&method.name) && !inherited.iter().any(|(name, _)| *name == method.name) {
                    inherited.push((method.name.clone(), method.calls.clone()));
                }
            }
            ancestor = class.base.clone();
        }
        let is_changing = |changing: &[String], called: &str| changing.iter().any(|known| known == called) || (!own(called) && base_changes(called));
        let mut changing: Vec<String> = Vec::new();
        loop {
            let mut grew = false;
            for (method, scan) in &scans {
                let name = method.func.name.as_str();
                if changing.iter().any(|known| known == name) {
                    continue;
                }
                let calls_changing = scan.calls.iter().any(|(called, on_self)| if *on_self { is_changing(&changing, called) } else { base_changes(called) });
                if !scan.assigned.is_empty() || !scan.in_place.is_empty() || calls_changing {
                    changing.push(name.to_string());
                    grew = true;
                }
            }
            for (name, calls) in &inherited {
                if !changing.contains(name) && !base_changes(name) && calls.iter().any(|called| is_changing(&changing, called)) {
                    changing.push(name.clone());
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        for method in &mut info.methods {
            method.changes = changing.contains(&method.name);
            if let Some((_, scan)) = scans.iter().find(|(found, _)| found.func.name.as_str() == method.name) {
                method.calls = scan.calls.iter().filter(|(_, on_self)| *on_self).map(|(called, _)| called.clone()).collect();
            }
        }
        info.inherited_changes = changing.iter().filter(|name| !own(name)).cloned().collect();
        for (_, scan) in &scans {
            for (attr, _, _) in &scan.assigned {
                if !info.attrs.contains(attr) {
                    info.attrs.push(attr.clone());
                }
            }
        }
        // A frozen record's methods cannot set `self`'s attributes.
        if info.frozen
            && let Some((_, scan)) = scans.iter().find(|(_, scan)| !scan.assigned.is_empty())
        {
            return fail("that is frozen cannot set an attribute of `self`: return a new one, `replace(self, ...)`", scan.assigned[0].2);
        }

        // Attributes changed in place: every value the class gives one must be new.
        let mut in_place: Vec<(String, TextSize)> = Vec::new();
        for (_, scan) in &scans {
            for found in &scan.in_place {
                if !in_place.iter().any(|(attr, _)| *attr == found.0) {
                    in_place.push(found.clone());
                }
            }
        }
        let own_name = info.name.clone();
        let classes = |name: &str| {
            name == own_name || self.class_named(name).is_some_and(|class| matches!(class.form, Form::Plain | Form::Record))
        };
        // What each attribute is given, the base's verdicts first: `fresh`
        // while every value is new, `shared` once one may be a caller's.
        let mut fresh = std::mem::take(&mut info.fresh);
        let mut shared = std::mem::take(&mut info.shared);
        let class_at = top.class.name.range().start();
        // The first place in this class an attribute is shared is the one to show.
        let share = |shared: &mut Vec<(String, Option<TextSize>, bool)>, attr: &str, at: Option<TextSize>, kinds: bool| {
            if !shared.iter().any(|(name, given, _)| name == attr && given.is_some()) {
                shared.retain(|(name, _, _)| name != attr);
                shared.push((attr.to_string(), at, kinds));
            }
        };
        if info.form == Form::Record {
            // A field holds what the caller gave, unless `__post_init__`
            // copies it first; with no `__post_init__` of its own, the base's
            // verdict on its fields stands.
            let own_post = scans.iter().find(|(method, _)| method.func.name.as_str() == "__post_init__");
            let base_fields = info.base.as_ref().map(|base| base.fields.clone()).unwrap_or_default();
            for field in &info.fields {
                let copied = match own_post {
                    Some((_, scan)) => scan
                        .top_assigned
                        .iter()
                        .any(|(name, value)| name == field && value.and_then(|value| fresh_value(value, &classes)).is_some()),
                    None if base_fields.contains(field) => continue,
                    None => false,
                };
                shared.retain(|(name, _, _)| name != field);
                if !copied {
                    share(&mut shared, field, None, false);
                }
            }
        }
        for (_, scan) in &scans {
            for (attr, value, at) in &scan.assigned {
                match value.and_then(|value| fresh_value(value, &classes)) {
                    None => share(&mut shared, attr, Some(*at), false),
                    Some(made) => match fresh.iter().find(|(name, _)| name == attr) {
                        Some((_, known)) if *known != made => share(&mut shared, attr, Some(*at), true),
                        Some(_) => {}
                        None => fresh.push((attr.clone(), made)),
                    },
                }
            }
        }
        fresh.retain(|(attr, _)| !shared.iter().any(|(name, _, _)| name == attr));
        // Attributes changed in place, here or by the base: every value
        // they are given must be new.
        let mut changed = std::mem::take(&mut info.changed);
        let mut changes_at: Vec<(String, TextSize)> = Vec::new();
        for (attr, at) in &in_place {
            if !changed.contains(attr) {
                changed.push(attr.clone());
            }
            if !changes_at.iter().any(|(name, _)| name == attr) {
                changes_at.push((attr.clone(), *at));
            }
        }
        for attr in &changed {
            let here = changes_at.iter().find(|(name, _)| name == attr).map(|(_, at)| *at);
            let at = |given: Option<TextSize>| given.or(here).unwrap_or(class_at);
            if let Some((_, given, kinds)) = shared.iter().find(|(name, _, _)| name == attr) {
                if *kinds {
                    return fail(format!("gives `self.{attr}` values of two kinds: keep it one kind, so it can be changed in place"), at(*given));
                }
                if info.fields.contains(attr) {
                    return fail(
                        format!("changes its field `{attr}` in place, but the caller gives that value, which may be live: copy it first, in `def __post_init__(self): self.{attr} = list(self.{attr})`, or set a new value, `self.{attr} = [*self.{attr}, x]`"),
                        at(*given),
                    );
                }
                return fail(
                    format!("gives `self.{attr}` a value it may share with a caller, and changes `self.{attr}` in place: give it a new one, `self.{attr} = list(...)`, `[]` or `{{}}`"),
                    at(*given),
                );
            }
            if !fresh.iter().any(|(name, _)| name == attr) {
                return fail(format!("changes `self.{attr}` in place, but never gives it a value of its own: set `self.{attr} = []` in `__init__`"), at(None));
            }
        }
        info.fresh = fresh;
        info.shared = shared;
        info.changed = changed;
        Ok(())
    }
}

/// `x: ClassVar[int] = 0`: a class attribute, not a field.
fn is_class_var(annotation: &PyExpr) -> bool {
    let head = match annotation {
        PyExpr::Subscript(subscript) => subscript.value.as_ref(),
        other => other,
    };
    matches!(head, PyExpr::Name(name) if name.id.as_str() == "ClassVar")
        || matches!(head, PyExpr::Attribute(attribute) if attribute.attr.as_str() == "ClassVar")
}

/// A value that is surely new, and what it is: a list, dict or set just
/// made, or an object of one of the app's classes.
pub(super) fn fresh_value(value: &PyExpr, is_class: &dyn Fn(&str) -> bool) -> Option<Made> {
    match value {
        PyExpr::Call(call) => match call.func.as_ref() {
            PyExpr::Name(name) if is_class(name.id.as_str()) => Some(Made::Object),
            PyExpr::Name(name) if matches!(name.id.as_str(), "dict" | "defaultdict" | "Counter") => Some(Made::Dict),
            PyExpr::Attribute(attribute) if attribute.attr.as_str() == "copy" && call.arguments.is_empty() => {
                // `self.items.copy()`: a list or a dict; which is not known here.
                None
            }
            _ => super::statements::fresh(value, &|_| None),
        },
        other => super::statements::fresh(other, &|_| None),
    }
}

/// What a method's body does to `self`.
#[derive(Default)]
struct Scan<'s> {
    self_name: Option<&'s str>,
    /// `self.x = value` anywhere: the attribute, the value, where.
    assigned: Vec<(String, Option<&'s PyExpr>, TextSize)>,
    /// `self.x = value` at the top of the body, not inside a branch or loop.
    top_assigned: Vec<(String, Option<&'s PyExpr>)>,
    /// `self.items[k] = v`, `del self.items[0]`: an attribute changed in place.
    in_place: Vec<(String, TextSize)>,
    /// `self.items.append(x)`: a method called on an attribute, which may change it.
    attr_calls: Vec<(String, String, TextSize)>,
    /// `self.method(...)` (true) and `super().method(...)` (false).
    calls: Vec<(String, bool)>,
    depth: usize,
}

impl<'s> Scan<'s> {
    fn is_self(&self, expr: &PyExpr) -> bool {
        matches!(expr, PyExpr::Name(name) if Some(name.id.as_str()) == self.self_name)
    }

    /// `self.x`: `x`.
    fn self_attr(&self, expr: &'s PyExpr) -> Option<String> {
        match expr {
            PyExpr::Attribute(attribute) if self.is_self(&attribute.value) => Some(attribute.attr.to_string()),
            _ => None,
        }
    }

    fn target(&mut self, target: &'s PyExpr, value: Option<&'s PyExpr>) {
        match target {
            PyExpr::Attribute(attribute) if self.is_self(&attribute.value) => {
                let attr = attribute.attr.to_string();
                if self.depth == 0 {
                    self.top_assigned.push((attr.clone(), value));
                }
                self.assigned.push((attr, value, target.range().start()));
            }
            // `self.items[k] = v` and `self.point.x = 1`: a change in place.
            PyExpr::Subscript(subscript) => {
                if let Some(attr) = self.self_attr(&subscript.value) {
                    self.in_place.push((attr, target.range().start()));
                }
            }
            PyExpr::Attribute(attribute) => {
                if let Some(attr) = self.self_attr(&attribute.value) {
                    self.in_place.push((attr, target.range().start()));
                }
            }
            PyExpr::Tuple(tuple) => tuple.elts.iter().for_each(|elt| self.target(elt, None)),
            PyExpr::List(list) => list.elts.iter().for_each(|elt| self.target(elt, None)),
            _ => {}
        }
    }

    fn stmt(&mut self, stmt: &'s Stmt) {
        use ruff_python_ast::visitor::{self, Visitor};
        match stmt {
            Stmt::Assign(assign) => {
                for target in &assign.targets {
                    self.target(target, Some(&assign.value));
                }
                self.visit_expr(&assign.value);
            }
            Stmt::AnnAssign(assign) => {
                self.target(&assign.target, assign.value.as_deref());
                if let Some(value) = &assign.value {
                    self.visit_expr(value);
                }
            }
            // `self.count += 1` sets it anew; `self.items[0] += 1` changes it in place.
            Stmt::AugAssign(assign) => {
                self.target(&assign.target, None);
                self.visit_expr(&assign.value);
            }
            Stmt::Delete(delete) => {
                for target in &delete.targets {
                    self.target(target, None);
                }
            }
            Stmt::If(_) | Stmt::For(_) | Stmt::While(_) | Stmt::Try(_) | Stmt::With(_) | Stmt::Match(_) => {
                self.depth += 1;
                visitor::walk_stmt(self, stmt);
                self.depth -= 1;
            }
            Stmt::FunctionDef(_) | Stmt::ClassDef(_) => {
                self.depth += 1;
                visitor::walk_stmt(self, stmt);
                self.depth -= 1;
            }
            other => visitor::walk_stmt(self, other),
        }
    }
}

impl<'s> ruff_python_ast::visitor::Visitor<'s> for Scan<'s> {
    fn visit_stmt(&mut self, stmt: &'s Stmt) {
        self.stmt(stmt);
    }

    fn visit_expr(&mut self, expr: &'s PyExpr) {
        if let PyExpr::Call(call) = expr
            && let PyExpr::Attribute(attribute) = call.func.as_ref()
        {
            let method = attribute.attr.to_string();
            if self.is_self(&attribute.value) {
                self.calls.push((method, true));
            } else if matches!(attribute.value.as_ref(), PyExpr::Call(inner) if matches!(inner.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "super")) {
                self.calls.push((method, false));
            } else if let Some(attr) = self.self_attr(&attribute.value) {
                self.attr_calls.push((attr, method, expr.range().start()));
            }
        }
        ruff_python_ast::visitor::walk_expr(self, expr);
    }
}


/// How a method call reaches its method.
pub(super) enum ObjectCall {
    /// On an object whose class is known here.
    Known(Arc<ClassInfo>),
    /// `super().m(...)`, in a method of this class.
    Super(Arc<ClassInfo>),
    /// `Stack.create(...)` or `cls.create(...)`: a static or class method.
    OnClass(Arc<ClassInfo>),
    /// On a value of a class not known here, by a name a method of one of
    /// the app's classes has.
    ByName,
}

/// ` (`x = Stack(...)`)`, for an error about changing an object of a known class.
/// What to do instead of changing an object this function did not make.
fn change_fix(class: Option<&str>) -> String {
    let example = class.map_or(String::new(), |class| format!(" (`x = {class}(...)`)"));
    format!("Call it on an object made here{example}, or give the class a method that returns a new object")
}

fn class_use<T>(problem: impl Into<String>, at: TextSize) -> Result<T, CompileError> {
    Err(CompileError::new(ErrorKind::ClassUse { problem: problem.into() }, at))
}

/// Whether a builtin value has a method of this name, so a call by it on a
/// value of unknown class may be either.
fn builtin_method(name: &str) -> bool {
    METHODS.iter().any(|(method, ..)| *method == name)
        || LIBRARY_METHODS.contains(&name)
        || MUTATORS.contains(&name)
        || name == "format"
}

/// Whether two methods take the same parameters, so a call binds alike.
fn same_params(a: &[Param], b: &[Param]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| a.name == b.name && a.keyword_only == b.keyword_only && a.collects == b.collects)
}

/// A name, or attributes of a name: read twice at no cost.
fn simple(expr: &PyExpr) -> bool {
    match expr {
        PyExpr::Name(_) => true,
        PyExpr::Attribute(attribute) => simple(&attribute.value),
        _ => false,
    }
}

/// `expr` with every `from` in it replaced by `to`.
fn substitute(expr: &mut Expr, from: &Expr, to: &Expr) {
    if expr == from {
        *expr = to.clone();
        return;
    }
    for child in expr.children_mut() {
        substitute(child, from, to);
    }
}

impl<'a> Analyser<'a> {
    /// The app's classes this file can see.
    fn classes(&self) -> impl Iterator<Item = &'a Arc<ClassInfo>> {
        self.components.iter().filter_map(|signature| signature.class.as_ref())
    }

    /// The app's class defined with this name, wherever it is imported from.
    pub(super) fn classes_by_name(&self, name: &str) -> Option<Arc<ClassInfo>> {
        self.classes().find(|class| class.name == name).cloned()
    }

    /// The class a call `C(...)` calls, unless a local hides it.
    pub(super) fn class_call(&self, call: &ast::ExprCall) -> Option<&'a Arc<ClassInfo>> {
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        self.class_named(name.id.as_str())
    }

    /// What a call surely makes new: an object, or a TypedDict's dict.
    pub(super) fn made_by_class(&self, call: &ast::ExprCall) -> Option<Made> {
        match self.class_call(call)?.form {
            Form::Plain | Form::Record => Some(Made::Object),
            Form::TypedDict => Some(Made::Dict),
            Form::Enum | Form::Error => None,
        }
    }

    /// Whether `name` is the one local by that name: no comprehension or
    /// lambda inside hides it.
    pub(super) fn sole_local(&self, name: &str) -> bool {
        self.locals.iter().filter(|(local, _)| local == name).count() == 1
    }

    /// Whether `expr` is `self` in a method of an object.
    fn is_this_object(&self, expr: &PyExpr) -> bool {
        matches!(expr, PyExpr::Name(name) if self.this.as_deref() == Some(name.id.as_str()))
            && matches!(self.this_kind, Some(MethodKind::Instance | MethodKind::Property))
    }

    /// Whether `expr` is `cls` in a class method.
    fn is_this_class(&self, expr: &PyExpr) -> bool {
        matches!(expr, PyExpr::Name(name) if self.this.as_deref() == Some(name.id.as_str()))
            && self.this_kind == Some(MethodKind::Class)
    }

    /// The class of the object `expr` is, when it is known here.
    pub(super) fn object_class(&self, expr: &PyExpr) -> Option<Arc<ClassInfo>> {
        match expr {
            _ if self.is_this_object(expr) => self.this_class.clone(),
            PyExpr::Name(name) => {
                let id = name.id.as_str();
                if !self.sole_local(id) {
                    return None;
                }
                self.typed.iter().rev().find(|(typed, _)| typed == id).map(|(_, class)| class.clone())
            }
            PyExpr::Call(call) => {
                self.class_call(call).filter(|class| matches!(class.form, Form::Plain | Form::Record)).cloned()
            }
            // `Color.RED`: a member of an Enum.
            PyExpr::Attribute(attribute) => match attribute.value.as_ref() {
                PyExpr::Name(name) => self
                    .class_named(name.id.as_str())
                    .filter(|class| class.form == Form::Enum && class.fields.iter().any(|member| member == attribute.attr.as_str()))
                    .cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether this function may change the object `expr` is: `self` in a
    /// method, an object it made, or an attribute of either that its class
    /// always gives a new object.
    pub(super) fn owns(&self, expr: &PyExpr) -> bool {
        match expr {
            _ if self.is_this_object(expr) => true,
            PyExpr::Name(name) => {
                let id = name.id.as_str();
                self.sole_local(id) && self.owned.iter().any(|(owned, made)| owned == id && *made == Made::Object)
            }
            PyExpr::Attribute(attribute) => self.owned_attr(attribute) == Some(Made::Object),
            _ => false,
        }
    }

    /// `self.items`: what it holds, when its class always gives it a new
    /// value, on an object this function may change.
    pub(super) fn owned_attr(&self, attribute: &ast::ExprAttribute) -> Option<Made> {
        let receiver = attribute.value.as_ref();
        if !self.owns(receiver) {
            return None;
        }
        self.object_class(receiver)?.fresh_attr(attribute.attr.as_str())
    }

    /// Whether a method call is on an object of one of the app's classes,
    /// and how it reaches the method.
    pub(super) fn object_method(&self, call: &ast::ExprCall) -> Option<ObjectCall> {
        if self.plain_methods {
            return None;
        }
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { return None };
        self.classes().next()?;
        let receiver = attribute.value.as_ref();
        let method = attribute.attr.as_str();
        // `super().__init__(...)`.
        if let PyExpr::Call(inner) = receiver
            && matches!(inner.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "super")
            && inner.arguments.is_empty()
            && let Some(class) = &self.this_class
        {
            return Some(ObjectCall::Super(class.clone()));
        }
        if self.is_this_class(receiver) {
            return self.this_class.clone().map(ObjectCall::OnClass);
        }
        if let PyExpr::Name(name) = receiver
            && let Some(class) = self.class_named(name.id.as_str())
        {
            return Some(ObjectCall::OnClass(class.clone()));
        }
        if let Some(class) = self.object_class(receiver) {
            return Some(ObjectCall::Known(class));
        }
        if self.module_of(receiver).is_some() || self.library_class(receiver).is_some() {
            return None;
        }
        if !self.classes().any(|class| class.methods.iter().any(|known| known.name == method && known.kind != MethodKind::Property)) {
            return None;
        }
        // A list, dict or set this function made.
        match receiver {
            PyExpr::Name(name) if self.owned.iter().any(|(owned, made)| owned == name.id.as_str() && *made != Made::Object) => {
                return None;
            }
            PyExpr::Attribute(attribute) if self.owned_attr(attribute).is_some_and(|made| made != Made::Object) => return None,
            _ => {}
        }
        Some(ObjectCall::ByName)
    }

    /// A method call on an object, as `object_method` found it reaches the method.
    pub(super) fn object_call(&self, expr: &PyExpr, call: &ast::ExprCall, how: ObjectCall) -> Result<Expr, CompileError> {
        let at = call.range().start();
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { unreachable!("a method call") };
        let receiver = attribute.value.as_ref();
        let method = attribute.attr.as_str();
        match how {
            ObjectCall::Super(class) => {
                if self.nested_def {
                    return class_use("`super()` works in a method itself, not in a function inside one", at);
                }
                let params = match class.base.as_ref().and_then(|base| base.method(method)) {
                    Some(found) => found.params.clone(),
                    // `object.__init__()`.
                    None if method == "__init__" && class.base.is_none() => Vec::new(),
                    None => {
                        let base = class.base.as_ref().map_or("object".to_string(), |base| format!("`{}`", base.name));
                        return class_use(format!("`super().{method}()`: {base}, which `{}` inherits from, has no method `{method}`", class.name), at);
                    }
                };
                let args = self.bind_args(call, &format!("super().{method}"), &params)?;
                Ok(Expr::Method { target: None, method: method.to_string(), args, fallback: None, bound: false })
            }
            ObjectCall::OnClass(class) => {
                let Some(found) = class.method(method) else {
                    return class_use(format!("`{}` has no method `{method}`", class.name), at);
                };
                if !matches!(found.kind, MethodKind::Static | MethodKind::Class) {
                    return class_use(
                        format!("`{}.{method}()` calls a method of an object on its class: call it on an object, `obj.{method}()`, or make it a `@staticmethod`", class.name),
                        at,
                    );
                }
                let args = self.bind_args(call, &format!("{}.{method}", class.name), &found.params)?;
                Ok(Expr::Method { target: Some(Box::new(self.expr(receiver)?)), method: method.to_string(), args, fallback: None, bound: false })
            }
            ObjectCall::Known(class) => match class.method(method) {
                Some(found) if found.kind == MethodKind::Property => {
                    class_use(format!("`{method}` is a property of `{}`: read it without `()`", class.name), at)
                }
                Some(found) => {
                    let changes = class.method_changes(method) || self.classes().any(|other| other.is_a(&class.name) && other.method_changes(method));
                    if changes && !self.owns(receiver) {
                        return Err(self.object_change(receiver, method, &class.name, at));
                    }
                    let args = self.bind_args(call, &format!("{}.{method}", class.name), &found.params)?;
                    let target = self.expr(receiver)?;
                    Ok(Expr::Method { target: Some(Box::new(target)), method: method.to_string(), args, fallback: None, bound: false })
                }
                // A subclass's, reached through `self` in its base.
                None if self.classes().any(|other| other.is_a(&class.name) && other.method(method).is_some()) => {
                    self.by_name(expr, call)
                }
                None => class_use(format!("`{}` has no method `{method}`", class.name), at),
            },
            ObjectCall::ByName => self.by_name(expr, call),
        }
    }

    /// `x.m(...)` on a value whose class is not known here: the method of
    /// whichever class it is; or, when a builtin value has a method by that
    /// name too, the builtin's for a value that is not an object.
    fn by_name(&self, expr: &PyExpr, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let at = call.range().start();
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { unreachable!("a method call") };
        let receiver = attribute.value.as_ref();
        let method = attribute.attr.as_str();
        let target = self.expr(receiver)?;
        // A str, number, list, dict or set: never an object.
        if self.kind(&target) != Kind::Unknown {
            return self.plain_method(expr);
        }
        let candidates: Vec<(&Arc<ClassInfo>, &Method)> = self
            .classes()
            .flat_map(|class| class.methods.iter().filter(|known| known.name == method && known.kind != MethodKind::Property).map(move |known| (class, known)))
            .collect();
        let changing = candidates
            .iter()
            .find(|(_, known)| known.changes)
            .map(|(class, _)| class.name.clone())
            .or_else(|| self.classes().find(|class| class.inherited_changes.iter().any(|known| known == method)).map(|class| class.name.clone()));
        if let Some(class) = changing
            && !self.owns(receiver)
        {
            return Err(self.object_change(receiver, method, &class, at));
        }
        let builtin = builtin_method(method);
        let by_position = call.arguments.keywords.is_empty() && !call.arguments.args.iter().any(|arg| matches!(arg, PyExpr::Starred(_)));
        let alike = candidates.windows(2).all(|pair| same_params(&pair[0].1.params, &pair[1].1.params));
        let positional = || -> Result<Vec<Option<Expr>>, CompileError> {
            call.arguments.args.iter().map(|arg| self.expr(arg).map(Some)).collect()
        };
        let args = match (alike, by_position) {
            (true, _) => match self.bind_args(call, method, &candidates[0].1.params) {
                Ok(args) => args,
                // As a builtin's call, it may be right.
                Err(_) if builtin && by_position => positional()?,
                Err(err) => return Err(err),
            },
            (false, true) => positional()?,
            (false, false) => {
                return class_use(
                    format!("`.{method}()` is a method of more than one class, with different parameters: pass its arguments by position"),
                    at,
                );
            }
        };
        let fallback = if builtin { self.plain_method(expr).ok() } else { None };
        let (fallback, bound) = match fallback {
            Some(mut fallback) if !simple(receiver) => {
                substitute(&mut fallback, &target, &Expr::VarRead("__o".into()));
                (Some(Box::new(fallback)), true)
            }
            fallback => (fallback.map(Box::new), false),
        };
        Ok(Expr::Method { target: Some(Box::new(target)), method: method.to_string(), args, fallback, bound })
    }

    /// The call as a builtin value's method, not an object's.
    fn plain_method(&self, expr: &PyExpr) -> Result<Expr, CompileError> {
        let mut plain = self.clone();
        plain.plain_methods = true;
        plain.expr(expr)
    }

    fn object_change(&self, receiver: &PyExpr, method: &str, class: &str, at: TextSize) -> CompileError {
        let target = match receiver {
            PyExpr::Name(name) => name.id.to_string(),
            PyExpr::Attribute(attribute) => format!("{}.{}", match attribute.value.as_ref() {
                PyExpr::Name(name) => name.id.as_str(),
                _ => "...",
            }, attribute.attr),
            _ => "the value".to_string(),
        };
        CompileError::new(
            ErrorKind::ObjectChange { what: format!("{target}.{method}()"), target, fix: change_fix(Some(class)) },
            at,
        )
    }

    /// `Stack(1)`, `Color("red")`, `Movie(title="x")`: what a call to one of
    /// the app's classes, other than a `@dataclass`, makes.
    pub(super) fn class_construct(&self, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let at = call.range().start();
        let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("a class call") };
        let local = name.id.to_string();
        let class = self.class_named(&local).expect("checked").clone();
        match class.form {
            Form::Plain => {
                self.concrete(&class, at)?;
                let args = self.bind_args(call, &local, &class.init)?;
                Ok(Expr::New { class: Box::new(Expr::VarRead(local)), args })
            }
            Form::Record => unreachable!("a record is made by `record_call`"),
            // `Color("red")`: the member with that value.
            Form::Enum => {
                let ([value], true) = (call.arguments.args.as_ref(), call.arguments.keywords.is_empty()) else {
                    return class_use(format!("`{local}(value)` takes one value, and gives the member that has it"), at);
                };
                Ok(Expr::Call { function: "pyEnumValue".into(), args: vec![Expr::VarRead(local), self.expr(value)?] })
            }
            Form::TypedDict => self.typed_dict(call, &class),
            Form::Error => class_use(
                format!("`{local}(...)` is an error: raise it where it is made, `raise {local}(\"...\")`"),
                at,
            ),
        }
    }

    /// `cls(...)` in a class method: an object of the class it is called on.
    pub(super) fn this_class_call(&self, call: &ast::ExprCall) -> Option<Result<Expr, CompileError>> {
        if !self.is_this_class(&call.func) {
            return None;
        }
        let class = self.this_class.clone()?;
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        let this = Expr::VarRead(name.id.to_string());
        Some((|| {
            self.concrete(&class, call.range().start())?;
            let args = self.bind_args(call, &class.name, &class.init)?;
            if class.form == Form::Record {
                let entries = class
                    .init
                    .iter()
                    .zip(args)
                    .filter_map(|(field, value)| value.map(|value| DictEntry::Pair(field.name.clone(), value)))
                    .collect();
                return Ok(Expr::Call { function: "make".into(), args: vec![this, Expr::Dict(entries)] });
            }
            Ok(Expr::New { class: Box::new(this), args })
        })())
    }

    /// An error unless the class has no abstract method left.
    pub(super) fn concrete(&self, class: &ClassInfo, at: TextSize) -> Result<(), CompileError> {
        match class.abstracts.as_slice() {
            [] => Ok(()),
            abstracts => class_use(
                format!(
                    "`{}` cannot be made: its abstract method{} `{}` must be defined by a class that inherits from it",
                    class.name,
                    if abstracts.len() == 1 { "" } else { "s" },
                    abstracts.join("`, `")
                ),
                at,
            ),
        }
    }

    /// `Movie(title="Up", year=2009)`: a dict with those keys, checked
    /// against the TypedDict's.
    fn typed_dict(&self, call: &ast::ExprCall, class: &ClassInfo) -> Result<Expr, CompileError> {
        let at = call.range().start();
        let mut entries = Vec::new();
        match call.arguments.args.as_ref() {
            [] => {}
            // `Movie(other)`: a copy of a dict.
            [one] if call.arguments.keywords.is_empty() => {
                return Ok(Expr::Dict(vec![DictEntry::Spread(self.expr(one)?)]));
            }
            _ => return class_use(format!("`{}(...)` takes its keys by name: `{}(title=...)`", class.name, class.name), at),
        }
        let mut given = Vec::new();
        let mut spread = false;
        for keyword in &call.arguments.keywords {
            let value = self.expr(&keyword.value)?;
            match &keyword.arg {
                None => {
                    spread = true;
                    entries.push(DictEntry::Spread(value));
                }
                Some(key) => {
                    if !class.fields.iter().any(|field| field == key.as_str()) {
                        return class_use(
                            format!("`{}` has no key `{key}`: its keys are {}", class.name, class.fields.iter().map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", ")),
                            keyword.range().start(),
                        );
                    }
                    given.push(key.to_string());
                    entries.push(DictEntry::Pair(key.to_string(), value));
                }
            }
        }
        if class.form == Form::TypedDict
            && !spread
            && let Some(missing) = class.required.iter().find(|key| !given.contains(key))
        {
            return class_use(format!("`{}(...)` is missing the key `{missing}`", class.name), at);
        }
        Ok(Expr::Dict(entries))
    }

    /// `Stack.LIMIT`, `Color.RED`, `self.items`: an attribute read directly
    /// when it is surely there. `None` leaves it to `pyAttr`, which raises
    /// Python's AttributeError.
    pub(super) fn class_attribute(&self, attribute: &ast::ExprAttribute) -> Option<Result<Expr, CompileError>> {
        let receiver = attribute.value.as_ref();
        let attr = attribute.attr.as_str();
        let at = attribute.range().start();
        let on_class = match receiver {
            _ if self.is_this_class(receiver) => self.this_class.clone(),
            PyExpr::Name(name) => self.class_named(name.id.as_str()).cloned(),
            _ => None,
        };
        if let Some(class) = on_class {
            let read = |base: Expr| Ok(Expr::Index { base: Box::new(base), index: Index::Field(attr.to_string()) });
            return Some(match class.form {
                _ if attr == "__name__" => Ok(Expr::Str(class.name.clone())),
                Form::Enum if class.fields.iter().any(|member| member == attr) => self.expr(receiver).and_then(read),
                Form::Enum => class_use(format!("`{}` has no member `{attr}`", class.name), at),
                Form::Plain | Form::Record if class.class_attr(attr) => self.expr(receiver).and_then(read),
                _ => class_use(format!("`{}` has no class attribute `{attr}`", class.name), at),
            });
        }
        let class = self.object_class(receiver)?;
        let surely = class.has_attr(attr) || (class.form == Form::Enum && matches!(attr, "name" | "value"));
        if !surely {
            return None;
        }
        Some(self.expr(receiver).map(|base| Expr::Index { base: Box::new(base), index: Index::Field(attr.to_string()) }))
    }

    /// `obj.x = value`: on an object this function may change.
    pub(super) fn set_attr(
        &self,
        attribute: &ast::ExprAttribute,
        value: Expr,
        body: &statements::Body,
        flow: &statements::Flow,
    ) -> Result<crate::ir::Statement, CompileError> {
        let receiver = attribute.value.as_ref();
        let attr = attribute.attr.to_string();
        let at = attribute.range().start();
        if !self.owns(receiver) {
            let class = self.object_class(receiver);
            let target = match receiver {
                PyExpr::Name(name) => name.id.to_string(),
                _ => "the value".to_string(),
            };
            // A dataclass's field, or one by that name when the class is not
            // known here: a new record, made by `replace`, is the way.
            let record = match &class {
                Some(class) => class.form == Form::Record && class.fields.contains(&attr),
                None => self.classes().any(|class| class.form == Form::Record && class.fields.contains(&attr)),
            };
            let fix = if record {
                format!("Make a new one instead: `{target} = replace({target}, {attr}=...)`")
            } else {
                change_fix(class.as_ref().map(|class| class.name.as_str()))
            };
            return Err(CompileError::new(ErrorKind::ObjectChange { what: format!("{target}.{attr} = ..."), target, fix }, at));
        }
        reserved(&attr, at)?;
        if let Some(class) = self.object_class(receiver) {
            if class.frozen {
                return class_use(format!("`{}` is frozen: make a new one, `replace(obj, {attr}=...)`", class.name), at);
            }
            if let Some(property) = class.method(&attr)
                && property.kind == MethodKind::Property
                && !class.setters.contains(&attr)
            {
                return class_use(format!("`{attr}` is a property of `{}` with no setter: give it one, `@{attr}.setter`", class.name), at);
            }
        }
        let target = self.value(receiver, body, flow)?;
        Ok(crate::ir::Statement::Change { target, change: crate::ir::Change::SetAttr { name: attr, value } })
    }

    /// `setattr(obj, "x", value)`, on an object this function may change.
    pub(super) fn setattr_call(
        &self,
        call: &ast::ExprCall,
        body: &statements::Body,
        flow: &statements::Flow,
    ) -> Result<crate::ir::Statement, CompileError> {
        let at = call.range().start();
        let ([object, name, value], true) = (call.arguments.args.as_ref(), call.arguments.keywords.is_empty()) else {
            return class_use("`setattr()` takes an object, an attribute's name and a value: `setattr(obj, \"x\", 1)`", at);
        };
        if !self.owns(object) {
            let class = self.object_class(object);
            let target = match object {
                PyExpr::Name(name) => name.id.to_string(),
                _ => "the value".to_string(),
            };
            let fix = change_fix(class.as_ref().map(|class| class.name.as_str()));
            return Err(CompileError::new(ErrorKind::ObjectChange { what: format!("setattr({target}, ...)"), target, fix }, at));
        }
        let args = vec![self.value(object, body, flow)?, self.value(name, body, flow)?, self.value(value, body, flow)?];
        Ok(crate::ir::Statement::Call(Expr::Call { function: "pySetattr".into(), args }))
    }
}

impl Analyser<'_> {
    /// `Color["RED"]`: an Enum's member by its name; `deck[0]`: an object's
    /// `__getitem__`.
    pub(super) fn class_subscript(&self, subscript: &ast::ExprSubscript) -> Option<Result<Expr, CompileError>> {
        let receiver = subscript.value.as_ref();
        if let PyExpr::Name(name) = receiver
            && let Some(class) = self.class_named(name.id.as_str())
        {
            if class.form != Form::Enum {
                return Some(class_use(format!("`{}[...]`: only an Enum's members are read by name", class.name), subscript.range().start()));
            }
            return Some((|| {
                Ok(Expr::Call { function: "pyEnumName".into(), args: vec![self.expr(receiver)?, self.expr(&subscript.slice)?] })
            })());
        }
        let class = self.object_class(receiver)?;
        class.method("__getitem__")?;
        Some((|| {
            Ok(Expr::Index { base: Box::new(self.expr(receiver)?), index: Index::Dynamic(Box::new(self.expr(&subscript.slice)?)) })
        })())
    }
}

impl Analyser<'_> {
    /// A class's definition, its methods' bodies read.
    pub(super) fn class_definition(&self, top: &ClassTop, signature: &Signature, values: ClassValues) -> Result<Definition, CompileError> {
        let info = signature.class.clone().expect("a class");
        let kind = match info.form {
            Form::Plain => ClassKind::Plain,
            Form::Record => ClassKind::Record,
            Form::Enum => ClassKind::Enum,
            Form::Error => ClassKind::Error,
            Form::TypedDict => unreachable!("a TypedDict has no definition"),
        };
        let base = match top.base {
            Some(PyExpr::Name(name)) if self.class_named(name.id.as_str()).is_some() => Some(name.id.to_string()),
            _ => None,
        };
        let mut methods = Vec::new();
        for method in &top.methods {
            let form = match method.kind {
                MethodKind::Instance => MethodForm::Instance,
                MethodKind::Static => MethodForm::Static,
                MethodKind::Class => MethodForm::Class,
                MethodKind::Property => MethodForm::Getter,
            };
            methods.push(self.method_definition(method.func, form, method.kind, &info)?);
            if let Some(setter) = method.setter {
                methods.push(self.method_definition(setter, MethodForm::Setter, MethodKind::Instance, &info)?);
            }
        }
        Ok(Definition::Class(Box::new(ClassDef {
            name: signature.name.clone(),
            kind,
            base,
            fields: info.fields.clone(),
            defaults: values.defaults,
            attrs: values.attrs,
            members: values.members,
            methods,
            frozen: info.frozen,
            order: info.order,
            tuple: info.tuple,
            parent_error: info.parent_error.clone(),
            at: top.class.range().start().to_u32(),
        })))
    }

    /// One method: a helper's body, with `self` or `cls` set to the object
    /// or class it is called on.
    fn method_definition(&self, func: &ast::StmtFunctionDef, form: MethodForm, kind: MethodKind, info: &Arc<ClassInfo>) -> Result<MethodDef, CompileError> {
        let mut params = super::signature::helper_params(func, self)?;
        let this = if kind == MethodKind::Static || params.is_empty() {
            None
        } else {
            Some(params.remove(0).name)
        };
        if form == MethodForm::Setter && params.len() != 1 {
            return fail(format!("setter `{}` takes `self` and the value", func.name), func.range().start());
        }
        let mut analyser = self.clone();
        analyser.this_class = Some(info.clone());
        analyser.this = this.clone();
        analyser.this_kind = Some(kind);
        // A static method has no object; neither its name is in scope.
        if let Some(this) = &this {
            analyser.locals.push((this.clone(), LocalKind::Value));
        }
        for param in &params {
            analyser.locals.push((param.name.clone(), LocalKind::Value));
        }
        let mut names: Vec<String> = this.iter().cloned().collect();
        names.extend(params.iter().map(|param| param.name.clone()));
        let (locals, body) = analyser.helper_body(func, &names)?;
        Ok(MethodDef {
            name: func.name.to_string(),
            form,
            this,
            params: params.into_iter().map(|param| (param.name, param.default)).collect(),
            locals,
            body,
            at: func.range().start().to_u32(),
        })
    }

    /// Parameters annotated with one of the app's classes, `s: Stack`, and
    /// locals every assignment of which makes an object of one class.
    pub(super) fn typed_names(&self, func: &ast::StmtFunctionDef, made: &std::collections::BTreeMap<String, Made>) -> Vec<(String, Arc<ClassInfo>)> {
        let mut typed = Vec::new();
        let parameters = &func.parameters;
        for param in parameters.posonlyargs.iter().chain(&parameters.args).chain(&parameters.kwonlyargs) {
            if let Some(PyExpr::Name(annotation)) = param.parameter.annotation.as_deref()
                && let Some(class) = self.class_named(annotation.id.as_str())
                && matches!(class.form, Form::Plain | Form::Record)
            {
                typed.push((param.parameter.name.to_string(), class.clone()));
            }
        }
        // Each local made an object: of which class, when it is always one.
        let mut classes: std::collections::BTreeMap<String, Option<String>> = std::collections::BTreeMap::new();
        struct Calls<'c>(&'c mut std::collections::BTreeMap<String, Option<String>>);
        impl<'s> ruff_python_ast::visitor::Visitor<'s> for Calls<'_> {
            fn visit_stmt(&mut self, stmt: &'s Stmt) {
                let found = match stmt {
                    Stmt::Assign(assign) => match (assign.targets.as_slice(), assign.value.as_ref()) {
                        ([PyExpr::Name(target)], PyExpr::Call(call)) => Some((target, call)),
                        _ => None,
                    },
                    Stmt::AnnAssign(assign) => match (assign.target.as_ref(), assign.value.as_deref()) {
                        (PyExpr::Name(target), Some(PyExpr::Call(call))) => Some((target, call)),
                        _ => None,
                    },
                    Stmt::FunctionDef(_) | Stmt::ClassDef(_) => return,
                    _ => None,
                };
                if let Some((target, call)) = found {
                    let class = match call.func.as_ref() {
                        PyExpr::Name(name) => Some(name.id.to_string()),
                        _ => None,
                    };
                    let entry = self.0.entry(target.id.to_string()).or_insert(class.clone());
                    if *entry != class {
                        *entry = None;
                    }
                }
                ruff_python_ast::visitor::walk_stmt(self, stmt);
            }
        }
        let mut calls = Calls(&mut classes);
        for stmt in &func.body {
            ruff_python_ast::visitor::Visitor::visit_stmt(&mut calls, stmt);
        }
        for (name, class) in classes {
            if made.get(&name) == Some(&Made::Object)
                && let Some(class) = class.and_then(|class| self.class_named(&class).cloned())
            {
                typed.push((name, class));
            }
        }
        typed
    }
}
