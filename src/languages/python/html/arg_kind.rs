//! The kind of a parameter, as a rendered signature marks it.

/// The kind of a parameter, as the rendered signature marks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::languages::python) enum ArgKind {
    PositionalOrKeyword,
    PositionalOnly,
    KeywordOnly,
    VariadicPositional,
    VariadicKeyword,
}

impl ArgKind {
    /// The name the adapter records for this kind in a symbol's `ext`.
    pub(in crate::languages::python) fn as_str(self) -> &'static str {
        match self {
            Self::PositionalOrKeyword => "positional or keyword",
            Self::PositionalOnly => "positional-only",
            Self::KeywordOnly => "keyword-only",
            Self::VariadicPositional => "variadic positional",
            Self::VariadicKeyword => "variadic keyword",
        }
    }
}
