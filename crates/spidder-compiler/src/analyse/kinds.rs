//! Kinds: the little the analyser knows about a value's type, which is
//! enough to tell where Python and JavaScript disagree (truthiness, `==`,
//! iteration) and to write the code that makes them agree.

use super::*;

/// The runtime functions that always give a float.
pub(super) const FLOAT_FUNCTIONS: &[&str] = &[
    "pyFloat", "pyMathSqrt", "pyMathCbrt", "pyMathExp", "pyMathExp2", "pyMathExpm1", "pyMathLog", "pyMathLog2",
    "pyMathLog10", "pyMathLog1p", "pyMathPow", "pyMathFabs", "pyMathFmod", "pyMathHypot", "pyMathDist", "pyMathSin",
    "pyMathCos", "pyMathTan", "pyMathAsin", "pyMathAcos", "pyMathAtan", "pyMathAtan2", "pyMathSinh", "pyMathCosh",
    "pyMathTanh", "pyMathAsinh", "pyMathAcosh", "pyMathAtanh", "pyMathDegrees", "pyMathRadians", "pyMathFsum",
    "pyStatFmean", "pyStatGeometricMean", "pyStatHarmonicMean", "pyStatStdev", "pyStatPstdev", "pyStatCovariance",
    "pyStatCorrelation", "pyTimeTime", "pyTimeMonotonic", "pyMathCopysign",
];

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
            // `a | b`, `a & b`, `a ^ b`: a set of sets, a dict of dicts, an
            // integer of integers. Where neither side says which, it can be
            // any of them, and an empty set or dict is false.
            Expr::Call { function, args } if matches!(function.as_str(), "pyBitOr" | "pyBitAnd" | "pyBitXor") => {
                let kinds: Vec<Kind> = args.iter().map(|arg| self.kind(arg)).collect();
                [Kind::Set, Kind::Dict, Kind::Scalar].into_iter().find(|kind| kinds.contains(kind)).unwrap_or(Kind::Unknown)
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
                Some(Signature { defines: Defines::Constant(kind, _), .. }) => *kind,
                _ => Kind::Unknown,
            },
            // A JavaScript function's `->` annotation says what it returns.
            Expr::Helper { name, .. } if self.local(name).is_none() => match self.definition(name) {
                Some(Signature { defines: Defines::Js(kind, _), .. }) => *kind,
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
            | Expr::Handler(_)
            | Expr::New { .. }
            | Expr::Method { .. } => {
                Kind::Unknown
            }
        }
    }

    /// Whether a value is a dict whatever happens: a dict made here, a
    /// constant or prop that is one, or a call that makes one. A state's
    /// first value says nothing of the values it is set to.
    pub(super) fn surely_dict(&self, expr: &Expr) -> bool {
        !matches!(expr, Expr::SignalRead(_)) && self.kind(expr) == Kind::Dict
    }

    /// Whether a value is surely a float, so a whole one is shown with
    /// Python's `.0`: `2.0`, not `2`. JavaScript has one kind of number, so
    /// this is known only from how the value was made, and it says `true`
    /// only where an int cannot be: a type hint does not count, as Python
    /// takes an int for `x: float`. A value that is not a number at all is
    /// shown as it would be anyway.
    pub(super) fn floaty(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Num(text) => text.contains(['.', 'e']) || text.ends_with("Infinity"),
            Expr::Arith { op: ArithOp::Div, .. } => true,
            Expr::Arith { left, right, .. } => self.floaty(left) || self.floaty(right),
            Expr::Concat(parts) => {
                !parts.iter().any(|part| matches!(part, Expr::Str(_))) && parts.iter().any(|part| self.floaty(part))
            }
            Expr::Neg(inner) => self.floaty(inner),
            Expr::Cond { then, otherwise, .. } => self.floaty(then) && self.floaty(otherwise),
            Expr::Call { function, args } => match function.as_str() {
                "pyAdd" => args.iter().any(|arg| self.floaty(arg)),
                // `abs(x)` and `round(x, 2)` are of `x`'s type; `round(x)` is an int.
                "pyAbs" => args.first().is_some_and(|arg| self.floaty(arg)),
                "pyRound" => args.len() == 2 && args[1] != Expr::None && self.floaty(&args[0]),
                "pySum" => args.get(1).is_some_and(|start| self.floaty(start)),
                function => FLOAT_FUNCTIONS.contains(&function),
            },
            // A helper of the file whose every `return` is a float.
            Expr::Helper { name, .. } if self.local(name).is_none() => {
                matches!(self.definition(name), Some(Signature { defines: Defines::Function(true, _), .. }))
            }
            // A constant set once, to a float.
            Expr::VarRead(name) if self.local(name).is_none() => {
                matches!(self.definition(name), Some(Signature { defines: Defines::Constant(_, true), .. }))
            }
            // A helper's own local, every one of whose values is a float.
            Expr::VarRead(name) => {
                let own = self.locals.iter().rposition(|(local, _)| local == name).is_some_and(|at| at < self.assignable);
                own && self.floats_here.iter().any(|local| local == name)
            }
            // `state(0.0)`, or a value worked out from floats. A state set to
            // an int later is shown as a float: the one guess here.
            Expr::SignalRead(name) if self.local(name).is_none() => {
                self.signals.iter().rev().find(|signal| &signal.name == name).is_some_and(|signal| self.floaty(&signal.initial))
            }
            _ => false,
        }
    }

    /// A value as text shows it, through `str()`: `floatStr` for a float,
    /// which gives `str()` of what turns out not to be a number. Never for
    /// `repr()`, which differs from `str()` for those.
    pub(super) fn shown(&self, expr: Expr) -> Expr {
        if self.floaty(&expr) { Expr::Call { function: "floatStr".into(), args: vec![expr] } } else { expr }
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
