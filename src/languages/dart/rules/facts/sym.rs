//! A symbol of one Dart snapshot, as the rules read it.

use super::hit::Hit;
use crate::ir::vocab::{SymbolKind, Visibility};

/// A symbol of one snapshot, keyed by its qualified name.
pub struct Sym {
    pub kind: Option<SymbolKind>,
    /// The kind as text: the normalised word, or the raw one when it has no normalised word.
    pub kind_word: String,
    pub name: String,
    pub visibility: Option<Visibility>,
    pub internal: bool,
    pub parent: Option<String>,
    pub file: Option<String>,
    pub line: Option<i64>,
}

impl Sym {
    /// True when the symbol has the given normalised kind.
    pub fn is_kind(&self, kind: SymbolKind) -> bool {
        self.kind == Some(kind)
    }

    /// The finding for this symbol, identified by its qualified name, with its own detail.
    pub fn hit(&self, qualified_name: &str, detail: impl Into<String>) -> Hit {
        Hit {
            symbol: qualified_name.to_string(),
            kind: self.kind_word.clone(),
            detail: detail.into(),
            file: self.file.clone(),
            line: self.line,
        }
    }
}
