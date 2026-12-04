//! A parameter of a Dart callable, with its written type and default.

/// A parameter of a callable, with its written type (empty when the snapshot has none).
#[derive(Clone)]
pub struct Param {
    pub pos: i64,
    pub name: String,
    /// The raw parameter kind: `positional` or `keyword_only` for Dart.
    pub kind: String,
    pub ty: String,
    pub optional: bool,
    /// The written default value, empty when there is none.
    pub default: String,
}

impl Param {
    /// True when the parameter is passed by position rather than by name.
    pub fn is_positional(&self) -> bool {
        self.kind == "positional"
    }

    /// True when the parameter has a default value in the written text.
    pub fn has_default(&self) -> bool {
        !self.default.is_empty()
    }
}
