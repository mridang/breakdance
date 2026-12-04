//! The text readers for signatures: a member's signature element, the parameters it lists, the type
//! parameters a heading declares, and the source text a member's declaration page shows.

use super::link::{Seen, TypeText};
use super::model::{Param, ParamKind, TypeParam};
use super::row::Row;
use super::site::Ctx;
use crate::base::html::{Brackets, Node};
use scraper::ElementRef;
use scraper::node::Node as DomNode;
use std::iter::once;

/// The round brackets of a declaration's source: only `(` and `)` count, and no string literal is
/// read, as a Dart declaration's parameter list is scanned.
const PARENS: Brackets = Brackets {
    pairs: &[('(', ')')],
    quotes: &[],
    arrows: false,
};

/// Reports whether the node sits inside an element that carries the class.
fn within(node: &Node<'_>, class: &str) -> bool {
    node.ancestors().iter().any(|a| a.has_class(class))
}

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
    /// The class of a return type, whose braces belong to a function type.
    const RETURN_TYPE_CLASS: &'static str = "returntype";
    /// The class of a type annotation, whose braces belong to a function type.
    const TYPE_ANNOTATION_CLASS: &'static str = "type-annotation";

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
        self.0.text()
    }

    /// Whether the signature lists parameters.
    pub(crate) fn has_parameters(&self) -> bool {
        self.0.has(Self::PARAMETER)
    }

    /// The parameters in document order, with what their types say. Dartdoc writes the braces of
    /// named and optional parameters as text between the `.parameter` elements, so the walk
    /// carries which groups are open as it goes. Inside a type or a return type, braces belong to
    /// a function type, so those are not parameters.
    pub(crate) fn params(&self, cx: &Ctx) -> (Vec<Param>, Seen) {
        let start: ((bool, bool), Vec<(Param, Seen)>) = ((false, false), vec![]);
        let (_, found) = self.0.0.descendants().fold(start, |(braces, found), n| {
            let in_type = n.ancestors().any(|x| {
                x.value()
                    .as_element()
                    .and_then(|el| el.attr("class"))
                    .is_some_and(|c| {
                        c.split_whitespace().any(|k| {
                            k == Self::RETURN_TYPE_CLASS || k == Self::TYPE_ANNOTATION_CLASS
                        })
                    })
            });
            match n.value() {
                DomNode::Text(_) if in_type => (braces, found),
                DomNode::Text(t) => (braces_after(braces, t), found),
                DomNode::Element(_) => {
                    let parameter = ElementRef::wrap(n)
                        .map(Node)
                        .filter(|p| {
                            p.has_class(Self::PARAMETER_CLASS)
                                && !p.has_class(Self::RETURN_TYPE_CLASS)
                                && !in_type
                        })
                        .and_then(|p| param(p, braces.0, braces.1, cx));
                    (braces, found.into_iter().chain(parameter).collect())
                }
                _ => (braces, found),
            }
        });
        let (params, seen): (Vec<Param>, Vec<Seen>) = found.into_iter().unzip();
        (params, Seen::all(seen))
    }
}

/// The brace groups open after a run of text: the named-parameter group and the optional group. A
/// run that opens a group sets it, and a run that closes one clears it.
fn braces_after((named, optional): (bool, bool), text: &str) -> (bool, bool) {
    (
        (named || text.contains('{')) && !text.contains('}'),
        (optional || text.contains('[')) && !text.contains(']'),
    )
}

/// Reads one parameter element: its name, how it is passed, its type and its default value.
fn param(p: Node<'_>, named: bool, optional: bool, cx: &Ctx) -> Option<(Param, Seen)> {
    let name = p.first(Signature::PARAMETER_NAME).map(|e| e.text())?;
    let required = p.text().starts_with("required ");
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
        .map(|e| e.text())
        .or_else(|| p.text().split_once(" = ").map(|(_, d)| d.to_string()))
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
            .all(Self::SIGNATURE)
            .into_iter()
            .filter(|s| !within(s, "signature"))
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
            .all(css)
            .into_iter()
            .filter(|p| !within(p, "type-parameter"))
            .map(|p| {
                let t = p.text();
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
        let open = flat.find(&head)? + head.len() - 1;
        let close = PARENS.matching_close(&flat, open)?;
        let inner = &flat[open + 1..close];
        let last: String = inner
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || ['_', '$'].contains(c))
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

/// The byte length of the balanced parenthesis group at the start of `text`, or the whole text
/// when the group never closes.
fn closing_paren(text: &str) -> usize {
    PARENS
        .matching_close(text, 0)
        .map_or(text.len(), |close| close + 1)
}
