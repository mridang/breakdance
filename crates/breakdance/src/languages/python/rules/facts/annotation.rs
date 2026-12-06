//! Whether an annotation change keeps every value the old annotation accepted. Griffe's diff never
//! compares annotations, so the Python rules that do share this reading of a widened annotation.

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
    /// and the new text is `T`. Every value the new annotation accepts was accepted before.
    pub(crate) fn narrows(&self) -> bool {
        self.from == format!("{} | None", self.to) || self.from == format!("Optional[{}]", self.to)
    }
}

#[cfg(test)]
#[path = "annotation.test.rs"]
mod tests;
