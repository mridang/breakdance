//! The finding a Dart rule reports before it is rendered, and the helpers that build one from a
//! symbol.

use super::facts::Facts;
use super::sym::Sym;

/// One finding before it is rendered. `kind` fills `{kind}`, `detail` fills `{detail}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Hit {
    pub(crate) symbol: String,
    pub(crate) kind: String,
    pub(crate) detail: String,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

/// A hit located at a symbol of one snapshot, identified by its qualified name.
pub(super) fn sym_hit(sym: &Sym, q: &str, detail: impl Into<String>) -> Hit {
    Hit {
        symbol: q.to_string(),
        kind: sym.kind_word.clone(),
        detail: detail.into(),
        file: sym.file.clone(),
        line: sym.line,
    }
}

/// A hit on the new side of a symbol that exists in both snapshots.
pub(super) fn at_new(f: &Facts, q: &str, detail: impl Into<String>) -> Hit {
    sym_hit(&f.new.syms[q], q, detail)
}
