//! Kinds: the little the analyser knows about a value's type, which is
//! enough to tell where Python and JavaScript disagree (truthiness, `==`,
//! iteration) and to write the code that makes them agree.

use super::*;

/// The kind of a value that is one of two kinds.
pub(super) fn join_kinds(a: Kind, b: Kind) -> Kind {
    if a == b { a } else { Kind::Unknown }
}

/// What the analyser knows statically about a value's type.
///
/// Coarse on purpose: it only needs to answer "do JavaScript and Python agree
/// here?". They agree on truthiness and `==` for scalars (strings, numbers,
/// booleans, `None`) and disagree for lists and dicts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Scalar,
    List,
    Tuple,
    Set,
    Dict,
    Unknown,
}

impl Kind {
    /// The Python type names, for diagnostics.
    pub(super) fn describe(self) -> &'static str {
        match self {
            Kind::Scalar => "a str, number, bool or None",
            Kind::List => "a list",
            Kind::Tuple => "a tuple",
            Kind::Set => "a set",
            Kind::Dict => "a dict",
            Kind::Unknown => "a value",
        }
    }
}

/// How a loop variable is bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum LocalKind {
    /// A list row's item, which is reactive: reading it subscribes.
    Row,
    /// A plain value: a value-position comprehension or a key function.
    Value,
    /// One name of `for i, todo in ...` in a list row: position `.1` of the
    /// row's item, `.0`, which is reactive.
    RowPart(String, usize),
    /// A test's `saved = calls()`: a value that is also a callback, so it
    /// can be given to a component's callback prop.
    Recorder,
    /// A function a helper defines inside itself, `def inner(x): ...`: its
    /// parameters are in the analyser's `nested`, by name.
    Function,
}

impl<'a> Analyser<'a> {
    /// Infer the kind of an analysed expression.
    pub(super) fn kind(&self, expr: &Expr) -> Kind {
        match expr {
            Expr::Str(_)
            | Expr::Num(_)
            | Expr::Bool(_)
            | Expr::None
            | Expr::Concat(_)
            | Expr::Compare { .. }
            | Expr::Not(_)
            | Expr::Truthy(_)
            | Expr::Contains { .. }
            | Expr::Builtin { func: Builtin::Len, .. } => Kind::Scalar,
            Expr::List(_)
            | Expr::ListConcat(_)
            | Expr::Comprehension { .. }
            | Expr::Builtin { func: Builtin::List | Builtin::Reversed | Builtin::Sorted, .. } => {
                Kind::List
            }
            Expr::Dict(_) => Kind::Dict,
            Expr::SignalRead(name) => {
                if self.local(name).is_some() {
                    return Kind::Unknown;
                }
                // The last of a name: a component's own shadows shared state.
                match self.signals.iter().rev().find(|signal| &signal.name == name) {
                    // `None` initially says nothing about later values.
                    Some(signal) if signal.initial == Expr::None => Kind::Unknown,
                    Some(signal) => self.kind(&signal.initial),
                    None => Kind::Unknown,
                }
            }
            Expr::PropRead(name) => self.prop(name).map_or(Kind::Unknown, |prop| prop.kind),
            Expr::Arith { op: ArithOp::Mul, left, right } => {
                let (left, right) = (self.kind(left), self.kind(right));
                if left == Kind::List || right == Kind::List {
                    Kind::List
                } else if left == Kind::Tuple || right == Kind::Tuple {
                    Kind::Tuple
                } else {
                    Kind::Scalar
                }
            }
            // `a - b` of two sets is a set.
            Expr::Arith { op: ArithOp::Sub, left, right }
                if self.kind(left) == Kind::Set || self.kind(right) == Kind::Set =>
            {
                Kind::Set
            }
            // `a + b` decided at run time, as a side's kind is unknown: two
            // tuples make a tuple, and anything else can be anything, such as
            // a date plus a timedelta, which `<` must compare as Python does.
            Expr::Call { function, args } if function == "pyAdd" => {
                if args.iter().any(|arg| self.kind(arg) == Kind::Tuple) { Kind::Tuple } else { Kind::Unknown }
            }
            // `abs(x)` is a number for a number; `abs(delta)` is a timedelta.
            Expr::Call { function, args } if function == "pyAbs" => {
                if args.iter().all(|arg| self.kind(arg) == Kind::Scalar) { Kind::Scalar } else { Kind::Unknown }
            }
            // `sum(items, start)` is of the start's kind: `sum(spans, timedelta())`
            // is a timedelta. Without one it starts at 0, so it is a number.
            Expr::Call { function, args } if function == "pySum" && args.len() == 2 => self.kind(&args[1]),
            // `a | b`, `a & b`, `a ^ b`: a set of sets, else an integer.
            Expr::Call { function, args } if matches!(function.as_str(), "pyBitOr" | "pyBitAnd" | "pyBitXor") => {
                if args.iter().any(|arg| self.kind(arg) == Kind::Set) { Kind::Set } else { Kind::Scalar }
            }
            // A number or a string when both sides are; otherwise anything:
            // `a + b` of two lists is a list, and `d2 - d1` of two dates a timedelta.
            Expr::Arith { left, right, .. } => {
                if self.kind(left) == Kind::Scalar && self.kind(right) == Kind::Scalar { Kind::Scalar } else { Kind::Unknown }
            }
            Expr::Neg(inner) => if self.kind(inner) == Kind::Scalar { Kind::Scalar } else { Kind::Unknown },
            Expr::Format { .. } => Kind::Scalar,
            Expr::Call { function, .. } => call_kind(function),
            Expr::Slice { base, .. } => match self.kind(base) {
                Kind::List => Kind::List,
                Kind::Tuple => Kind::Tuple,
                Kind::Scalar => Kind::Scalar,
                _ => Kind::Unknown,
            },
            Expr::Logical { native: true, .. } => Kind::Scalar,
            Expr::Cond { then, otherwise, .. } => {
                let (then, otherwise) = (self.kind(then), self.kind(otherwise));
                if then == otherwise { then } else { Kind::Unknown }
            }
            // A constant's kind is known; a loop variable's is not.
            Expr::VarRead(name) if self.local(name).is_none() => match self.definition(name) {
                Some(Signature { defines: Defines::Constant(kind), .. }) => *kind,
                _ => Kind::Unknown,
            },
            // A JavaScript function's `->` annotation says what it returns.
            Expr::Helper { name, .. } if self.local(name).is_none() => match self.definition(name) {
                Some(Signature { defines: Defines::Js(kind), .. }) => *kind,
                _ => Kind::Unknown,
            },
            // `has` gives a bool, `find_all` a list; what `find` gives is not
            // a Python value, and a read may be a record's field of any kind.
            Expr::Await { value, .. } | Expr::Walrus { value, .. } => self.kind(value),
            Expr::Bind { .. } => Kind::Scalar,
            Expr::Test(call) => match call.function.as_str() {
                "has" => Kind::Scalar,
                "findAll" => Kind::List,
                _ => Kind::Unknown,
            },
            Expr::VarRead(_)
            | Expr::Index { .. }
            | Expr::Logical { .. }
            | Expr::Helper { .. }
            | Expr::Own { .. }
            | Expr::Lambda { .. }
            | Expr::Function { .. }
            | Expr::New { .. }
            | Expr::Method { .. } => {
                Kind::Unknown
            }
        }
    }

    // --- Diagnostics ----------------------------------------------------

    /// Wrap `expr` so it is tested with Python's truthiness, unless it is a
    /// scalar, where JavaScript already agrees.
    pub(super) fn truthy(&self, expr: Expr) -> Expr {
        if self.kind(&expr) == Kind::Scalar {
            expr
        } else {
            Expr::Truthy(Box::new(expr))
        }
    }

    /// Ensure a comprehension source is a list, converting strings and dicts
    /// the way Python iterates them.
    /// What a `for` loop walks: a list or tuple as it is, anything else
    /// through `iterate`, which walks a generator lazily.
    pub(super) fn loop_source(&self, source: Expr) -> Expr {
        if matches!(self.kind(&source), Kind::List | Kind::Tuple) {
            source
        } else {
            Expr::Call { function: "iterate".into(), args: vec![source] }
        }
    }

    pub(super) fn iterable(&self, source: Expr) -> Expr {
        if matches!(self.kind(&source), Kind::List | Kind::Tuple) {
            source
        } else {
            Expr::Builtin { func: Builtin::List, arg: Box::new(source) }
        }
    }

}
