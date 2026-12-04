//! A symbol and a parameter of one snapshot, as the Dart rules read them.

use crate::ir::vocab::{SymbolKind, Visibility};

/// A symbol of one snapshot, keyed by its qualified name.
pub(super) struct Sym {
    pub(super) kind: Option<SymbolKind>,
    /// The kind as text: the normalised word, or the raw one when it has no normalised word.
    pub(super) kind_word: String,
    pub(super) name: String,
    pub(super) visibility: Option<Visibility>,
    pub(super) internal: bool,
    pub(super) parent: Option<String>,
    pub(super) file: Option<String>,
    pub(super) line: Option<i64>,
}

/// A parameter of a callable, with its written type (empty when the snapshot has none).
#[derive(Clone)]
pub(super) struct Param {
    pub(super) pos: i64,
    pub(super) name: String,
    /// The raw parameter kind: `positional` or `keyword_only` for Dart.
    pub(super) kind: String,
    pub(super) ty: String,
    pub(super) optional: bool,
    /// The written default value, empty when there is none.
    pub(super) default: String,
}
