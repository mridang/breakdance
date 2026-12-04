//! What rustdoc elides from a declaration: fields, variants and the tuple positions shown as `_`.

/// The elisions of one declaration or variant.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stripped {
    pub(crate) fields: bool,
    pub(crate) variants: bool,
    /// Tuple positions rendered as `_`.
    pub(crate) positions: Vec<usize>,
}

impl Stripped {
    /// The elisions a declaration's text announces: `private fields`, `fields omitted` or
    /// `variants omitted`.
    pub(crate) fn of_declaration(raw: &str) -> Self {
        Self {
            fields: raw.contains("private fields") || raw.contains("fields omitted"),
            variants: raw.contains("variants omitted"),
            positions: vec![],
        }
    }
}
