//! Whether an annotation change keeps every value the old annotation accepted. Griffe's diff never
//! compares annotations, so the Python rules that do share this reading of a widened annotation.

use super::Lineage;
use crate::base::html::Brackets;

/// An annotation's text before and after a change, when the two differ.
pub(crate) struct Annotation<'a> {
    from: &'a str,
    to: &'a str,
}

impl<'a> Annotation<'a> {
    /// The change from one annotation text to another, or `None` when the texts are the same.
    pub(crate) fn between(from: &'a str, to: &'a str) -> Option<Self> {
        (from != to).then_some(Self { from, to })
    }

    /// Whether the new text only widens the old one to `T | None` or `Optional[T]`, which keeps
    /// every value the old annotation accepted.
    pub(crate) fn widens(&self) -> bool {
        self.to == format!("{} | None", self.from) || self.to == format!("Optional[{}]", self.from)
    }

    /// Whether the new text only narrows the old one: the old text is `T | None` or `Optional[T]`
    /// and the new text is `T`, or the new text is a union of some members of the old union, such
    /// as `Union[int, str]` to `int`. Every value the new annotation accepts was accepted before.
    pub(crate) fn narrows(&self) -> bool {
        if self.from == format!("{} | None", self.to)
            || self.from == format!("Optional[{}]", self.to)
        {
            return true;
        }
        let (old, new) = (members(self.from), members(self.to));
        new.len() < old.len() && new.iter().all(|m| old.contains(m))
    }

    /// Whether the new text is `Any`, which accepts every value the old text did.
    pub(crate) fn widens_to_any(&self) -> bool {
        matches!(
            self.to,
            "Any" | "typing.Any" | "typing_extensions.Any" | "object"
        )
    }

    /// Whether every member of the new text is a member of the old one or a class of the old one's
    /// lineage, as `narrower` says, so the new annotation only narrows to a subclass.
    pub(crate) fn narrows_to_subclass(&self, lineage: &Lineage<'_>) -> bool {
        let (old, new) = (members(self.from), members(self.to));
        !new.is_empty()
            && new
                .iter()
                .all(|n| old.iter().any(|o| o == n || lineage.narrower(n, o)))
    }

    /// Whether every member of the old text is a member of the new one or has a class of the new
    /// one's lineage above it, as `wider` says, so a parameter still takes what it took.
    pub(crate) fn widens_to_superclass(&self, lineage: &Lineage<'_>) -> bool {
        let (old, new) = (members(self.from), members(self.to));
        !old.is_empty()
            && old
                .iter()
                .all(|o| new.iter().any(|n| o == n || lineage.wider(o, n)))
    }

    /// Whether the new text is a union that keeps every member of the old text, such as `str` to
    /// `Union[str, bytes]` or `str | bytes`. A parameter that accepts more types still takes every
    /// argument the old one did.
    pub(crate) fn widens_union(&self) -> bool {
        let (old, new) = (members(self.from), members(self.to));
        new.len() > old.len() && old.iter().all(|m| new.contains(m))
    }
}

/// The members of a union written as `Union[A, B]` or `A | B`, each with its spaces removed. Any
/// other text is a single member.
fn members(text: &str) -> Vec<String> {
    let text = text.trim();
    let inner = text
        .strip_prefix("Union[")
        .and_then(|rest| rest.strip_suffix(']'));
    let parts = match inner {
        Some(inner) => Brackets::default().split_top(inner, ','),
        None => Brackets::default().split_top(text, '|'),
    };
    parts
        .into_iter()
        .map(|part| part.split_whitespace().collect())
        .collect()
}

#[cfg(test)]
#[path = "annotation.test.rs"]
mod tests;
