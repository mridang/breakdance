//! The finding of one rule before it is rendered, and the helper that builds one from a symbol.

/// One thing a check found: the symbol it is about and the detail the message shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hit {
    pub(crate) symbol: String,
    pub(crate) detail: String,
}

/// A hit on a symbol with the detail the message shows.
pub(crate) fn hit(symbol: &str, detail: impl Into<String>) -> Hit {
    Hit {
        symbol: symbol.to_string(),
        detail: detail.into(),
    }
}
