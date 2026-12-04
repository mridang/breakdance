//! One finding of a change before it is rendered: the symbol it is about and the detail it shows.

/// One thing a change shows: the qualified name of the symbol and the detail the message shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hit {
    /// Qualified name of the symbol the hit is about.
    pub(crate) symbol: String,
    /// The text the message template shows as `{detail}`.
    pub(crate) detail: String,
}

impl Hit {
    /// A hit on the symbol with the given qualified name and detail.
    pub(crate) fn new(symbol: &str, detail: impl Into<String>) -> Self {
        Hit {
            symbol: symbol.to_string(),
            detail: detail.into(),
        }
    }
}
