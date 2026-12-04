//! The attribute of a symbol that the rules compare: its native type and its value.

/// The attribute of a symbol that has no signature: its native type and its value. An absent type
/// or value is stored as the empty text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Attribute {
    /// Native type text, empty when the symbol has none.
    pub(crate) ty: String,
    /// Value text, empty when the symbol has none.
    pub(crate) value: String,
}

impl Attribute {
    /// The type as a message shows it: `no type` when the type text is empty.
    pub(crate) fn type_label(&self) -> &str {
        if self.ty.is_empty() {
            "no type"
        } else {
            &self.ty
        }
    }

    /// The value as a default-value message shows it: a missing value reads as `null`.
    pub(crate) fn value_or_null(&self) -> &str {
        if self.value.is_empty() {
            "null"
        } else {
            &self.value
        }
    }
}
