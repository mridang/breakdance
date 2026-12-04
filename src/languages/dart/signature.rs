//! The text readers for signatures: a member's signature element, the parameters it lists, the type
//! parameters a heading declares, and the source text a member's declaration page shows.

use super::link::{Seen, TypeText};
use super::model::{Param, ParamKind, TypeParam};
use super::node::Node;
use super::row::Row;
use super::site::Ctx;
use scraper::ElementRef;
use scraper::node::Node as DomNode;
use std::iter::once;
use std::ops::ControlFlow;

/// The `.signature` element of a member row.
#[derive(Clone, Copy)]
pub(crate) struct Signature<'a>(Node<'a>);

impl<'a> Signature<'a> {
    /// The class of a parameter element.
    const PARAMETER_CLASS: &'static str = "parameter";
    /// The name of a parameter.
    const PARAMETER_NAME: &'static str = ".parameter-name";
    /// The type of a parameter.
    const TYPE_ANNOTATION: &'static str = ".type-annotation";
    /// The default value of a parameter.
    const DEFAULT_VALUE: &'static str = ".default-value";
    /// The parameter elements of a signature.
    const PARAMETER: &'static str = ".parameter";

    /// Wraps a `.signature` element.
    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// The element this signature wraps.
    pub(crate) fn node(&self) -> Node<'a> {
        self.0
    }

    /// The signature text, with its whitespace collapsed.
    pub(crate) fn text(&self) -> String {
        self.0.read()
    }

    /// Whether the signature lists parameters.
    pub(crate) fn has_parameters(&self) -> bool {
        self.0.first(Self::PARAMETER).is_some()
    }

    /// The parameters in document order, with what their types say. Dartdoc writes the braces of
    /// named and optional parameters as text between the `.parameter` elements, so a walk tracks
    /// them as it goes. Inside a type or a return type, braces belong to a function type, so those
    /// are not parameters.
    pub(crate) fn params(&self, cx: &Ctx) -> (Vec<Param>, Seen) {
        let found: Vec<(Param, Seen)> = self
            .0
            .element()
            .descendants()
            .scan((false, false), |state, n| {
                let in_type = n.ancestors().any(|x| {
                    x.value()
                        .as_element()
                        .and_then(|el| el.attr("class"))
                        .is_some_and(|c| {
                            c.split_whitespace()
                                .any(|k| matches!(k, "type-annotation" | "returntype"))
                        })
                });
                Some(match n.value() {
                    DomNode::Text(t) => {
                        if !in_type {
                            state.0 = (state.0 || t.contains('{')) && !t.contains('}');
                            state.1 = (state.1 || t.contains('[')) && !t.contains(']');
                        }
                        None
                    }
                    DomNode::Element(_) => ElementRef::wrap(n)
                        .map(Node::wrap)
                        .filter(|p| {
                            p.has_class(Self::PARAMETER_CLASS)
                                && !p.has_class("returntype")
                                && !in_type
                        })
                        .map(|p| (p, state.0, state.1)),
                    _ => None,
                })
            })
            .flatten()
            .filter_map(|(p, named, optional)| param(p, named, optional, cx))
            .collect();
        let (params, seen): (Vec<Param>, Vec<Seen>) = found.into_iter().unzip();
        (params, Seen::all(seen))
    }
}

/// Reads one parameter element: its name, how it is passed, its type and its default value.
fn param(p: Node<'_>, named: bool, optional: bool, cx: &Ctx) -> Option<(Param, Seen)> {
    let name = p.first(Signature::PARAMETER_NAME).map(|e| e.read())?;
    let required = p.read().starts_with("required ");
    let kind = match (named, optional, required) {
        (true, _, true) => ParamKind::RequiredNamed,
        (true, _, false) => ParamKind::OptionalNamed,
        (false, true, _) => ParamKind::OptionalPositional,
        _ => ParamKind::RequiredPositional,
    };
    let (ty, seen) = match p.first(Signature::TYPE_ANNOTATION) {
        Some(t) => {
            let (text, seen) = TypeText::new(t).read(cx);
            (Some(text), seen)
        }
        None => (None, Seen::default()),
    };
    let default = p
        .first(Signature::DEFAULT_VALUE)
        .map(|e| e.read())
        .or_else(|| p.read().split_once(" = ").map(|(_, d)| d.to_string()))
        .map(|d| d.trim_start_matches('=').trim().to_string());
    Some((
        Param {
            name,
            kind,
            ty,
            default,
        },
        seen,
    ))
}

impl<'a> Row<'a> {
    /// The member's own signature, and its generic signature (`<R extends Object>`) when it has
    /// one. Signatures nested in a type (`Map<K, T>`) are not the member's own.
    pub(crate) fn signatures(&self) -> (Option<Signature<'a>>, Option<Signature<'a>>) {
        let sigs: Vec<Signature<'a>> = self
            .dt
            .select(Self::SIGNATURE)
            .into_iter()
            .filter(|s| !s.has_ancestor_class("signature"))
            .map(Signature::new)
            .collect();
        let sig = sigs
            .iter()
            .copied()
            .find(|s| s.text().starts_with('(') || s.has_parameters())
            .or_else(|| sigs.last().copied());
        let generic = sigs.iter().copied().find(|s| s.text().starts_with('<'));
        (sig, generic)
    }
}

impl TypeParam {
    /// The type parameters under `scope`, found by a CSS selector. A bound names its own type
    /// parameters inside the outer span, so those are not new ones.
    pub(crate) fn read_in(scope: &Node<'_>, css: &str) -> Vec<TypeParam> {
        scope
            .select(css)
            .into_iter()
            .filter(|p| !p.has_ancestor_class("type-parameter"))
            .map(|p| {
                let t = p.read();
                match t.split_once(" extends ") {
                    Some((n, b)) => TypeParam {
                        name: n.to_string(),
                        bound: Some(b.to_string()),
                    },
                    None => TypeParam {
                        name: t,
                        bound: None,
                    },
                }
            })
            .collect()
    }
}

/// A declaration's source text, as the page shows it.
pub(crate) struct SourceText<'a>(&'a str);

impl<'a> SourceText<'a> {
    /// The source text of a declaration.
    pub(crate) fn new(text: &'a str) -> Self {
        Self(text)
    }

    /// Whether the declaration has `kw name` as two words (`get name`, `set name(`).
    pub(crate) fn declares(&self, kw: &str, name: &str) -> bool {
        let words: Vec<&str> = self
            .0
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .filter(|w| !w.is_empty())
            .collect();
        words.windows(2).any(|w| w[0] == kw && w[1] == name)
    }

    /// The parameter name in a setter declaration (`set name(Type value);`).
    pub(crate) fn setter_param(&self, name: &str) -> Option<String> {
        let flat = self.0.split_whitespace().collect::<Vec<_>>().join(" ");
        let head = format!("set {name}(");
        let at = flat.find(&head)? + head.len();
        let inner_end = flat[at..]
            .char_indices()
            .try_fold(1usize, |depth, (i, c)| match c {
                '(' => ControlFlow::Continue(depth + 1),
                ')' if depth == 1 => ControlFlow::Break(i),
                ')' => ControlFlow::Continue(depth - 1),
                _ => ControlFlow::Continue(depth),
            })
            .break_value()?;
        let inner = &flat[at..at + inner_end];
        let last: String = inner
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        (!last.is_empty()).then_some(last)
    }

    /// The annotations written before the declaration, without the `@` and with their arguments
    /// (`Deprecated('use x')`), and whether the declaration is a `factory`.
    pub(crate) fn leading_annotations(&self) -> (Vec<String>, bool) {
        let (anns, rest) = annotations(self.0.trim_start());
        let factory = rest.split_whitespace().next() == Some("factory");
        (anns, factory)
    }
}

/// The annotations at the start of the text, and the text after them.
fn annotations(text: &str) -> (Vec<String>, &str) {
    match text.strip_prefix('@') {
        None => (vec![], text),
        Some(after_at) => {
            let name_end = after_at
                .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(after_at.len());
            let name = &after_at[..name_end];
            let rest = after_at[name_end..].trim_start();
            let (args, rest) = if rest.starts_with('(') {
                let end = closing_paren(rest);
                (&rest[..end], rest[end..].trim_start())
            } else {
                ("", rest)
            };
            let ann = format!("{name}{args}");
            let (tail, rest) = annotations(rest);
            let anns = if ann.is_empty() {
                tail
            } else {
                once(ann).chain(tail).collect()
            };
            (anns, rest)
        }
    }
}

/// The byte length of the balanced parenthesis group at the start of `text`, or the whole text.
fn closing_paren(text: &str) -> usize {
    text.char_indices()
        .try_fold(0usize, |depth, (i, c)| match c {
            '(' => ControlFlow::Continue(depth + 1),
            ')' if depth == 1 => ControlFlow::Break(i + 1),
            ')' => ControlFlow::Continue(depth - 1),
            _ => ControlFlow::Continue(depth),
        })
        .break_value()
        .unwrap_or(text.len())
}
