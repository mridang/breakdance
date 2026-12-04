//! The typed Rust-specific half of a rustdoc entry; the shared half lives on the entry itself.

use crate::model::{Deprecation, Symbol, Unresolved, Visibility};

/// An attribute line of an item declaration.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Attribute {
    /// `#[non_exhaustive]`.
    NonExhaustive,
    /// Any other attribute, as the text between `#[` and `]`.
    Other(String),
}

impl Attribute {
    /// The attribute named by the text between `#[` and `]`.
    pub(crate) fn parse(text: String) -> Self {
        match text.as_str() {
            "non_exhaustive" => Self::NonExhaustive,
            _ => Self::Other(text),
        }
    }

    /// The text between `#[` and `]`.
    pub(crate) fn text(self) -> String {
        match self {
            Self::NonExhaustive => "non_exhaustive".into(),
            Self::Other(t) => t,
        }
    }
}

/// What the page elides from a declaration.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Stripped {
    pub(crate) fields: bool,
    pub(crate) variants: bool,
    /// Tuple positions rendered as `_`.
    pub(crate) positions: Vec<usize>,
}

/// A rustdoc object's Rust-specific data. `rest` keeps what the model already types (type
/// parameters, supertypes, signature, type, value, remaining extras).
#[derive(Default)]
pub(crate) struct RustSig {
    pub(crate) rest: Option<Symbol>,
    pub(crate) visibility: Option<Visibility>,
    pub(crate) deprecation: Option<Deprecation>,
    pub(crate) internal: bool,
    pub(crate) attributes: Vec<Attribute>,
    pub(crate) portability: Option<String>,
    pub(crate) stripped: Stripped,
    /// Whether a trait can be made into a trait object, when the page says.
    pub(crate) dyn_compatible: Option<bool>,
    /// The crate's own version; set on the crate root only.
    pub(crate) crate_version: Option<String>,
    /// Gaps found while reading the page; set on the page's own entry only.
    pub(crate) unresolved: Vec<Unresolved>,
    /// (documented target id, public path it is re-exported as); set on the page's entry only.
    pub(crate) reexports: Vec<(String, String)>,
    /// The rustdoc version of the page's `rustdoc-vars` meta tag.
    pub(crate) version: Option<String>,
    /// Whether the page is the crate root; set on the page's entry only.
    pub(crate) crate_root: bool,
}

#[cfg(test)]
#[path = "sig.test.rs"]
mod tests;
