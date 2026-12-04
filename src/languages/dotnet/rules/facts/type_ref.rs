//! The written text of a type, as the adapter stores it.

/// The written text of one type. Its text is `None` when the snapshot holds no text for it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TypeRef(Option<String>);

impl TypeRef {
    /// A type with the given written text, or none.
    pub(crate) fn new(text: Option<String>) -> Self {
        Self(text)
    }

    /// The text a message prints: the type itself, or `<none>` when there is no text.
    pub(crate) fn or_none(&self) -> String {
        self.0.clone().unwrap_or_else(|| "<none>".to_owned())
    }
}
