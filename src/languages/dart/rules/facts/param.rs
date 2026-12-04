//! How a Dart parameter is passed.

use crate::ir::rules::core::param::Param;

/// The Dart facts of a parameter: whether it is positional, and its written default.
pub(crate) trait Passing {
    /// Whether the parameter is passed by position rather than by name.
    fn is_positional(&self) -> bool;

    /// The written default value, when the parameter has a non-empty one.
    fn default_value(&self) -> Option<&str>;
}

impl Passing for Param {
    fn is_positional(&self) -> bool {
        self.kind() == "positional"
    }

    fn default_value(&self) -> Option<&str> {
        self.default_text().filter(|d| !d.is_empty())
    }
}
