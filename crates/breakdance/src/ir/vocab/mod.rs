//! Normalised vocabulary of the IR. Every value is a closed set of names; the raw word a
//! language used is kept next to it in the tables (see `schema.rs`), never replaced.

#[macro_use]
mod macros;

mod access;
mod modifier;
mod origin;
mod param;
mod relation;
mod symbol;

#[cfg(test)]
mod tests;

pub use access::{Visibility, VisibilityBasis};
pub use modifier::Modifier;
pub use origin::Origin;
pub use param::ParamKind;
pub use relation::RelationKind;
pub use symbol::SymbolKind;

use std::fmt;

/// A stored word that is not part of its vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownWord {
    pub vocabulary: &'static str,
    pub word: String,
}

impl fmt::Display for UnknownWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown {} word {:?}", self.vocabulary, self.word)
    }
}

impl std::error::Error for UnknownWord {}
