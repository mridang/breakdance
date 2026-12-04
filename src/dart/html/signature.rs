//! A signature element of a member row: a parameter list, a generic list or a type.

use super::node::Node;
use super::row::Row;

/// The `.signature` element of a member row.
#[derive(Clone, Copy)]
pub(crate) struct Signature<'a>(Node<'a>);

impl<'a> Signature<'a> {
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
