//! A name or dotted path as a page writes it: its last segment and whether it is private.

/// A name or dotted path, as the page writes it.
#[derive(Clone, Copy)]
pub(super) struct Name<'a>(pub(super) &'a str);

impl<'a> Name<'a> {
    /// The last segment of a dotted path, or the whole name when it has no dot.
    pub(super) fn last(self) -> &'a str {
        self.0.rsplit('.').next().unwrap_or(self.0)
    }

    /// A dunder name, `__name__`.
    pub(super) fn is_dunder(self) -> bool {
        self.0.len() > 4 && self.0.starts_with("__") && self.0.ends_with("__")
    }

    /// An underscore-private name: a leading underscore that is not a dunder.
    pub(super) fn is_private(self) -> bool {
        self.0.starts_with('_') && !self.is_dunder()
    }
}
