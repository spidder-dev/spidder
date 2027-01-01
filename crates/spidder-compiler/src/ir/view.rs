//! Views: the element tree a component returns, its props, and the
//! handlers and actions its events run.

use super::*;

/// An element's event handler, e.g. `on_click=lambda: set_count(count + 1)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    /// DOM event name, e.g. `click`.
    pub event: String,
    /// What runs when the event fires. A lambda takes at most one parameter,
    /// which receives the event's value (see `Handler::gives_value`).
    pub callback: Callback,
    /// Whether the callback receives the event's value: what was typed or
    /// picked for `input`/`change`, the key for `keydown`/`keyup`, the files
    /// for `drop`.
    pub gives_value: bool,
}

/// A function value: an element's handler, or a callback prop's argument.
#[derive(Debug, Clone, PartialEq)]
pub enum Callback {
    /// `lambda a, b: action`. `at` is the byte offset of its body: a
    /// breakpoint on that line stops when the lambda runs.
    Lambda { params: Vec<String>, action: Action, at: u32 },
    /// A callback prop passed on unchanged, e.g. `on_click=on_save`.
    Forward(String),
}

/// The body of a lambda: calls that tell some state about the event.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// `set_count(count + 1)`.
    Set { setter: String, arg: Expr },
    /// `on_select(item["id"])`: a callback prop, called with arguments.
    Call { callback: String, args: Vec<Expr> },
    /// `(add(), set_text(""))`: several, in order.
    Sequence(Vec<Action>),
    /// `add() if key == "Enter" else None`: one or the other, or nothing.
    If { test: Expr, then: Box<Action>, otherwise: Option<Box<Action>> },
    /// `navigate("/users/" + id)`: go to another page of the app. With
    /// `replace=True` the visit replaces the current one in the history. With
    /// `scroll=False` the page stays where it is scrolled to.
    Navigate { to: Expr, replace: bool, scroll: bool },
    /// `focus(tab_id)`: move the keyboard focus to the element with that id,
    /// once the page shows what the handler changed.
    Focus { id: Expr },
    /// `set_theme("dark")`: show the page light, dark or as the device is.
    SetTheme { choice: Expr },
    /// `upload.cancel()`: stop the request a sending function has out.
    Cancel { function: String },
}

impl Action {
    /// Every expression the action evaluates, in order.
    pub fn exprs(&self) -> Vec<&Expr> {
        match self {
            Action::Set { arg, .. } | Action::Navigate { to: arg, .. } | Action::Focus { id: arg }
            | Action::SetTheme { choice: arg } => vec![arg],
            Action::Call { args, .. } => args.iter().collect(),
            Action::Cancel { .. } => Vec::new(),
            Action::Sequence(actions) => actions.iter().flat_map(Action::exprs).collect(),
            Action::If { test, then, otherwise } => {
                let mut exprs = vec![test];
                exprs.extend(then.exprs());
                if let Some(otherwise) = otherwise {
                    exprs.extend(otherwise.exprs());
                }
                exprs
            }
        }
    }
}

/// What a component's parameter receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropRole {
    /// A value, read through a getter.
    Value,
    /// A function to call: named `on_*` or annotated `Callable`.
    Callback,
    /// Elements to place in the component's view: the `children` parameter.
    Children,
    /// A function that builds elements from arguments, called in the view:
    /// annotated `Callable[[A, B], Element]`, as in a Table's `cell`.
    Builder,
}

/// One of a component's parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    pub name: String,
    pub role: PropRole,
    /// The default, used when the caller does not pass this prop. Always a
    /// constant: it is analysed with nothing in scope.
    pub default: Option<Expr>,
}

/// An argument passed to a component, already bound to its parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    /// Passed as a getter, so the child tracks the parent's state.
    Value(Expr),
    Callback(Callback),
    /// Built by the child, wherever it places `children`, inside the child's
    /// scope: a hidden slot is never built, and a removed one is disposed.
    Children(Vec<Node>),
    /// `cell=lambda row, key: ...`: built by the child wherever it calls the
    /// prop, with the child's values; `None` there means "the child's own".
    Builder(Builder),
}

/// What a caller passes for a prop that builds elements.
#[derive(Debug, Clone, PartialEq)]
pub enum Builder {
    /// A lambda. Its parameters are read like a list row's item: reactive,
    /// so what it builds updates when the values it was given change.
    Lambda { params: Vec<String>, choice: Choice },
    /// The caller's own prop of the same kind, passed on.
    Forward(String),
}

impl Arg {
    /// The nodes an argument may build: `children`, or a builder lambda's
    /// branches. Walks of the view tree go through these too.
    pub fn nodes(&self) -> Vec<&Node> {
        match self {
            Arg::Children(nodes) => nodes.iter().collect(),
            Arg::Builder(Builder::Lambda { choice, .. }) => choice.nodes(),
            Arg::Value(_) | Arg::Callback(_) | Arg::Builder(Builder::Forward(_)) => Vec::new(),
        }
    }

    pub fn nodes_mut(&mut self) -> Vec<&mut Node> {
        match self {
            Arg::Children(nodes) => nodes.iter_mut().collect(),
            Arg::Builder(Builder::Lambda { choice, .. }) => choice.nodes_mut(),
            Arg::Value(_) | Arg::Callback(_) | Arg::Builder(Builder::Forward(_)) => Vec::new(),
        }
    }
}

impl Choice {
    /// Every node it may build, in any branch.
    pub fn nodes(&self) -> Vec<&Node> {
        match self {
            Choice::Nothing => Vec::new(),
            Choice::Build(node) => vec![node],
            Choice::When { then, otherwise, .. } => {
                let mut nodes = then.nodes();
                nodes.extend(otherwise.nodes());
                nodes
            }
            Choice::Given { otherwise, .. } => otherwise.nodes(),
        }
    }

    pub fn nodes_mut(&mut self) -> Vec<&mut Node> {
        match self {
            Choice::Nothing => Vec::new(),
            Choice::Build(node) => vec![node],
            Choice::When { then, otherwise, .. } => {
                let mut nodes = then.nodes_mut();
                nodes.extend(otherwise.nodes_mut());
                nodes
            }
            Choice::Given { otherwise, .. } => otherwise.nodes_mut(),
        }
    }

    /// The values it reads to choose: its tests, and what it gives to the
    /// component's own props.
    pub fn values_mut(&mut self) -> Vec<&mut Expr> {
        match self {
            Choice::Nothing | Choice::Build(_) => Vec::new(),
            Choice::When { test, then, otherwise } => {
                let mut values = vec![test];
                values.extend(then.values_mut());
                values.extend(otherwise.values_mut());
                values
            }
            Choice::Given { args, otherwise, .. } => {
                let mut values: Vec<&mut Expr> = args.iter_mut().collect();
                values.extend(otherwise.values_mut());
                values
            }
        }
    }
}

/// What a builder builds: the branches of its lambda's `a if test else b`,
/// down to elements or `None`. The child builds the one chosen and swaps it
/// only when the choice changes, as a conditional does.
#[derive(Debug, Clone, PartialEq)]
pub enum Choice {
    /// `None`: nothing of the caller's, so the child shows its own.
    Nothing,
    Build(Box<Node>),
    When { test: Expr, then: Box<Choice>, otherwise: Box<Choice> },
    /// `cell(row, key) or other`, where `cell` is a prop of the component
    /// the lambda is in: what that builder chooses, or `otherwise` when it
    /// gives `None`. Both may give `None`, and then so does this: as a
    /// `Node::Pick` it would be a region, perhaps empty, but never `None`.
    Given {
        /// Byte offset of the call in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        builder: String,
        args: Vec<Expr>,
        otherwise: Box<Choice>,
    },
}

/// A node in the component's view tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        /// HTML tag, e.g. `div`.
        tag: String,
        /// Tailwind utility classes. A constant is written once at
        /// construction; an expression that reads state gets one effect.
        class_name: Option<Expr>,
        /// Other attributes such as `placeholder` or `disabled`, static or
        /// dynamic like `class_name`. `None` and `False` omit the attribute;
        /// `True` sets it empty, as HTML boolean attributes expect.
        attrs: Vec<(String, Expr)>,
        handlers: Vec<Handler>,
        /// `use=lambda el: draw_chart(el, points)`: JavaScript given the
        /// element once it is on the page, again when what it reads changes.
        uses: Vec<Use>,
        children: Vec<Node>,
    },
    /// A text child. Dynamic text becomes an effect over one text node.
    Text(Expr),
    /// Conditional rendering: `then if test else otherwise` in child position.
    ///
    /// Only the *truthiness* of `test` is tracked. `count > 0` going from 1 to
    /// 2 leaves the branch alone; only a flip between true and false swaps it.
    /// A branch of `None` renders nothing.
    Show {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        test: Expr,
        then: Option<Box<Node>>,
        otherwise: Option<Box<Node>>,
    },
    /// Keyed list rendering: `[row for var in source]` in child position.
    ///
    /// Each row is built once per key and then kept. When the list changes,
    /// surviving rows are reused (and moved, if reordered), new keys get new
    /// rows, and rows whose keys vanished are disposed. Inside a row, `var`
    /// is reactive: if a key's item is replaced, only the nodes that read the
    /// changed parts update.
    Each {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        /// The list, as an expression. Re-evaluated when it changes.
        source: Expr,
        /// The loop variable's name.
        var: String,
        /// `for i, todo in ...`: the names the item is unpacked into, read
        /// from `var` by position. Empty for a single name.
        unpack: Vec<String>,
        /// Key function body over a plain `var`. `None` keys by the item
        /// itself.
        key: Option<Expr>,
        /// The row template. Always an element, a text node, or a component
        /// whose root is an element, so a row is exactly one DOM node.
        row: Box<Node>,
    },
    /// Another component, built in place. Its body runs once, here.
    Component {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        name: String,
        /// Arguments bound to parameter names, as Python would bind them.
        /// Parameters left out take their default inside the component.
        args: Vec<(String, Arg)>,
    },
    /// Where a component places the `children` it was given.
    Slot(String),
    /// `cell(row, key) or fallback`: where a component calls a prop that
    /// builds elements. The arguments are passed as live values; when the
    /// caller's lambda gives `None`, `fallback` is built (or nothing).
    Pick {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        builder: String,
        args: Vec<Expr>,
        fallback: Option<Box<Node>>,
    },
    /// `Router({"/": Home, "/users/<id>": User}, not_found=NotFound)`: the
    /// page whose pattern matches the URL's path.
    ///
    /// A page is built when its route starts to match and kept while it
    /// does. Moving between paths of the same route (`/users/1` to
    /// `/users/2`) builds nothing: the page's params change, and only the
    /// nodes that read them update.
    Router {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        /// In the order written. The runtime picks the most specific match,
        /// so the order does not matter.
        routes: Vec<Route>,
        /// Shown when no route matches; `None` shows nothing.
        not_found: Option<String>,
        /// Shown in place of a page that raised an error, and whether it
        /// takes the error's text as `message`; `None` shows nothing.
        error: Option<(String, bool)>,
    },
}

/// One row of a `Router`'s table: a path pattern and the page it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// As written, e.g. `/users/<id>`.
    pub pattern: String,
    pub segments: Vec<Segment>,
    /// The component shown, which takes each param as a prop of its name.
    pub page: String,
}

impl Route {
    /// The names of the pattern's params, e.g. `id` in `/users/<id>`.
    pub fn params(&self) -> impl Iterator<Item = &str> {
        self.segments.iter().filter_map(|segment| match segment {
            Segment::Param(name) => Some(name.as_str()),
            Segment::Fixed(_) => None,
        })
    }
}

/// One part of a path pattern, between slashes.
#[derive(Debug, Clone, PartialEq)]
pub enum Segment {
    /// Text the path must have here, e.g. `users`.
    Fixed(String),
    /// `<id>`: any one part of the path, given to the page as `id`.
    Param(String),
}

/// `use=lambda el: ...` on an element: `body`, with `param` the element,
/// run once the element is on the page and again when what `body` reads
/// changes. A function it returns is called before the next run, and when
/// the element leaves the page.
#[derive(Debug, Clone, PartialEq)]
pub struct Use {
    pub param: String,
    pub body: Expr,
    pub at: u32,
}

/// Where a signal's value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    State,
    Fetch,
    Send,
    /// What `copy, copied, error = clipboard()` says of the last copy.
    Clipboard,
    /// `total = sum(...)` in a component body: worked out from other values,
    /// and recalculated when they change. Its `initial` is the expression.
    Computed,
    /// The first name of `path, query = location()`: the URL's path, within
    /// the app.
    UrlPath,
    /// The second: the query string, as a dict.
    UrlQuery,
    /// `cart, set_cart = state([])` at the top of a file: one value every
    /// component that reads it shares. Seen only while a component is
    /// analysed; the value itself is a `Definition::SharedValue`.
    Shared,
}
