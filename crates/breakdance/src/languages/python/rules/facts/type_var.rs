//! The bound of a type variable as its declaration is written, `TypeVar('T', bound=int)`, and
//! whether a new bound keeps every type argument the old one accepted.

use super::{Annotation, Lineage};
use crate::base::html::Brackets;

/// A `TypeVar(...)` declaration read into its bound and the rest of its arguments.
pub(crate) struct TypeVarText<'a> {
    rest: Vec<&'a str>,
    bound: Option<&'a str>,
}

impl<'a> TypeVarText<'a> {
    /// The declaration written as `text`, or `None` when the text is not a call of `TypeVar`.
    fn parse(text: &'a str) -> Option<Self> {
        let (callee, args) = text.trim().split_once('(')?;
        let args = args.strip_suffix(')')?;
        let named = callee.trim().rsplit('.').next() == Some("TypeVar");
        let parts: Vec<&str> = Brackets::default()
            .split_top(args, ',')
            .into_iter()
            .map(str::trim)
            .collect();
        let is_bound = |part: &str| part.trim_start().starts_with("bound=");
        let found = parts
            .iter()
            .find(|part| is_bound(part))
            .map(|part| part.trim_start().trim_start_matches("bound=").trim());
        named.then(|| Self {
            rest: parts
                .iter()
                .filter(|part| !is_bound(part))
                .copied()
                .collect(),
            bound: found,
        })
    }
}

impl TypeVarText<'_> {
    /// Whether the old declaration `old` becomes the new declaration `new` by loosening its bound
    /// only: the bound is dropped, or the new bound accepts the old one, as the lineage of the two
    /// sides reads it. Every type argument that satisfied the old bound satisfies the new one. A
    /// declaration that gains a bound, or changes anything else, is not loosened.
    pub(crate) fn loosened(old: &str, new: &str, lineage: &Lineage<'_>) -> bool {
        let (Some(old), Some(new)) = (TypeVarText::parse(old), TypeVarText::parse(new)) else {
            return false;
        };
        let kept = old.rest == new.rest;
        kept && match (old.bound, new.bound) {
            (_, None) => true,
            (None, Some(_)) => false,
            (Some(from), Some(to)) => Annotation::between(from, to).is_none_or(|change| {
                change.widens()
                    || change.widens_union()
                    || change.widens_to_any()
                    || change.widens_to_superclass(lineage)
            }),
        }
    }
}

#[cfg(test)]
#[path = "type_var.test.rs"]
mod tests;
