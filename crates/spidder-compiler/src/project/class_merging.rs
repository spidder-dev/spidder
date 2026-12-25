//! Class merging: drop the code that merges `class_name` into a
//! component's classes when no caller ever passes one.

use super::*;

/// Whether `className` is `""` in every component a release bundle ships:
/// no call passes `className=` other than `""` or the caller's own
/// `className` (`Menu` hands its own to its `Button`), every `className`
/// parameter defaults to `""`, and no component the entry file exports takes
/// one, since a page can mount those from JavaScript with any props it
/// likes. Passing on a `className` that is always `""` passes `""`, so these
/// together make every one of them `""`. `modules` lists the shipped files,
/// the entry at `entry`.
///
/// Then `merge_classes(ours, className)` is always `ours`, and the bundle
/// can leave out the runtime's class merging, about 2 KB gzipped, in an app
/// that uses `spidder.ui` without restyling it.
pub(super) fn class_names_always_empty(modules: &[&ModuleIR], entry: usize) -> bool {
    let components = || modules.iter().flat_map(|module| module.components.iter());
    let takes_class_name = |component: &ComponentIR| component.props.iter().any(|prop| prop.name == "className");
    let defaults_empty = components()
        .flat_map(|component| component.props.iter())
        .filter(|prop| prop.name == "className")
        .all(|prop| prop.default == Some(Expr::Str(String::new())));
    defaults_empty
        && !modules[entry].components.iter().any(takes_class_name)
        && !components().any(|component| passes_class_name(&component.root))
}

/// Whether a view passes a component a `className` that may not be `""`,
/// anywhere inside it.
pub(super) fn passes_class_name(node: &Node) -> bool {
    match node {
        Node::Element { children, .. } => children.iter().any(passes_class_name),
        Node::Show { then, otherwise, .. } => then.iter().chain(otherwise.iter()).any(|branch| passes_class_name(branch)),
        Node::Each { row, .. } => passes_class_name(row),
        Node::Component { args, .. } => args.iter().any(|(name, arg)| match arg {
            Arg::Value(Expr::PropRead(prop)) if prop == "className" => false,
            Arg::Value(Expr::Str(text)) if text.is_empty() => false,
            Arg::Children(_) | Arg::Builder(_) => arg.nodes().into_iter().any(passes_class_name),
            _ => name == "className",
        }),
        Node::Pick { fallback, .. } => fallback.iter().any(|node| passes_class_name(node)),
        // A page gets only its path's params, and a `<className>` param
        // would be text from the URL.
        Node::Router { routes, .. } => routes.iter().any(|route| route.params().any(|name| name == "className")),
        Node::Text(_) | Node::Slot(_) => false,
    }
}

/// Compile `merge_classes(ours, className)` as `ours`, for a bundle where
/// `className` is always `""` (see `class_names_always_empty`). Calls left
/// anywhere this does not look, such as in a handler, keep the runtime's
/// merging: that costs size, never correctness.
pub(super) fn drop_class_merging(module: &mut ModuleIR) {
    for component in &mut module.components {
        for signal in &mut component.signals {
            plain_classes(&mut signal.initial);
        }
        plain_classes_in(&mut component.root);
    }
}

pub(super) fn plain_classes_in(node: &mut Node) {
    match node {
        Node::Element { class_name, attrs, children, .. } => {
            class_name.iter_mut().for_each(plain_classes);
            attrs.iter_mut().for_each(|(_, value)| plain_classes(value));
            children.iter_mut().for_each(plain_classes_in);
        }
        Node::Text(value) => plain_classes(value),
        Node::Show { test, then, otherwise, .. } => {
            plain_classes(test);
            then.iter_mut().chain(otherwise.iter_mut()).for_each(|branch| plain_classes_in(branch));
        }
        Node::Each { source, key, row, .. } => {
            plain_classes(source);
            key.iter_mut().for_each(plain_classes);
            plain_classes_in(row);
        }
        Node::Component { args, .. } => {
            for (_, arg) in args {
                match arg {
                    Arg::Value(value) => plain_classes(value),
                    Arg::Children(nodes) => nodes.iter_mut().for_each(plain_classes_in),
                    Arg::Builder(crate::ir::Builder::Lambda { choice, .. }) => {
                        choice.values_mut().into_iter().for_each(plain_classes);
                        choice.nodes_mut().into_iter().for_each(plain_classes_in);
                    }
                    Arg::Callback(_) | Arg::Builder(crate::ir::Builder::Forward(_)) => {}
                }
            }
        }
        Node::Pick { args, fallback, .. } => {
            args.iter_mut().for_each(plain_classes);
            fallback.iter_mut().for_each(|node| plain_classes_in(node));
        }
        Node::Slot(_) | Node::Router { .. } => {}
    }
}

pub(super) fn plain_classes(expr: &mut Expr) {
    expr.children_mut().into_iter().for_each(plain_classes);
    if let Expr::Call { function, args } = expr {
        let merges_nothing = match args.as_slice() {
            [_] => true,
            [_, yours] => matches!(yours, Expr::PropRead(name) if name == "className")
                || *yours == Expr::Str(String::new()),
            _ => false,
        };
        if function == "mergeClasses" && merges_nothing {
            *expr = args.swap_remove(0);
        }
    }
}
