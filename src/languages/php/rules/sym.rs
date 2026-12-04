//! The facts of a symbol that the rules compare: the symbol with its signature and parameter facts.

use crate::ir::vocab::{Modifier, SymbolKind, Visibility};
use std::collections::HashSet;

/// One symbol of one snapshot, read into the facts the rules compare.
#[derive(Debug, Clone, Default)]
pub(crate) struct Sym {
    pub(crate) kind: Option<SymbolKind>,
    pub(crate) visibility: Option<Visibility>,
    /// Qualified name of the containing symbol, as the snapshot writes it.
    pub(crate) parent: Option<String>,
    pub(crate) internal: bool,
    pub(crate) modifiers: HashSet<Modifier>,
    /// Native type text, `None` when the symbol has no type.
    pub(crate) ty: Option<String>,
    /// Value text, `None` when the symbol has none.
    pub(crate) value: Option<String>,
    /// Identity of each supertype: the resolved target, else the written text.
    pub(crate) supertypes: Vec<String>,
    pub(crate) signature: Option<Signature>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

/// The signature facts of a callable: its parameters, return type and by-reference flag.
#[derive(Debug, Clone)]
pub(crate) struct Signature {
    pub(crate) returns: Option<String>,
    pub(crate) returns_by_ref: bool,
    /// Parameters in position order.
    pub(crate) params: Vec<Param>,
}

/// One parameter's facts: its name, type and the flags the rules compare.
#[derive(Debug, Clone)]
pub(crate) struct Param {
    pub(crate) name: String,
    pub(crate) by_ref: bool,
    /// Has a default value, or is variadic; a caller may omit it.
    pub(crate) optional: bool,
    pub(crate) variadic: bool,
    pub(crate) ty: Option<String>,
}
