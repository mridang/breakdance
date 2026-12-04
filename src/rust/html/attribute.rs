//! An attribute line of an item declaration, such as `#[non_exhaustive]`.

/// An attribute of a declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Attribute {
    /// `#[non_exhaustive]`.
    NonExhaustive,
    /// Any other attribute, as the text between `#[` and `]`.
    Other(String),
}

impl Attribute {
    /// The attribute named by the text between `#[` and `]`.
    pub(crate) fn parse(text: &str) -> Self {
        match text {
            "non_exhaustive" => Self::NonExhaustive,
            _ => Self::Other(text.to_string()),
        }
    }

    pub(crate) fn is_non_exhaustive(&self) -> bool {
        *self == Self::NonExhaustive
    }

    /// The text between `#[` and `]`.
    pub(crate) fn text(&self) -> String {
        match self {
            Self::NonExhaustive => "non_exhaustive".into(),
            Self::Other(t) => t.clone(),
        }
    }
}
