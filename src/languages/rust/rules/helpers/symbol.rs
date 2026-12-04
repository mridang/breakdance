//! Rust breakage rule helpers: Symbol, impl_Symbol, Side.

use std::collections::{BTreeSet, HashMap, HashSet};

/// One symbol of a snapshot, with the facts the Rust rules compare.
pub(crate) struct Symbol {
    pub(crate) qualified: String,
    pub(crate) name: String,
    pub(crate) source_kind: String,
    pub(crate) parent: Option<String>,
    pub(crate) value: Option<String>,
    pub(crate) deprecated: bool,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
    pub(crate) modifiers: BTreeSet<String>,
    pub(crate) attrs: HashMap<String, String>,
    /// `(relation word, written type)` for every supertype and trait impl of this symbol.
    pub(crate) relations: Vec<(String, String)>,
}

/// The accessors the rules use to read one symbol: its names, kind, relations and attributes.
impl Symbol {
    pub(crate) fn is_callable(&self) -> bool {
        matches!(self.source_kind.as_str(), "function" | "method")
    }

    pub(crate) fn has(&self, modifier: &str) -> bool {
        self.modifiers.contains(modifier)
    }

    pub(crate) fn attr(&self, key: &str) -> Option<&str> {
        self.attrs.get(key).map(String::as_str)
    }

    pub(crate) fn is_non_exhaustive(&self) -> bool {
        self.has("non_exhaustive")
    }

    pub(crate) fn has_stripped_fields(&self) -> bool {
        self.attr("ext.has_stripped_fields") == Some("true")
    }

    pub(crate) fn has_stripped_variants(&self) -> bool {
        self.attr("ext.has_stripped_variants") == Some("true")
    }

    /// The written type of every relation with this word, in snapshot order.
    pub(crate) fn related(&self, relation: &str) -> Vec<&str> {
        self.relations
            .iter()
            .filter(|(word, _)| word == relation)
            .map(|(_, text)| text.as_str())
            .collect()
    }
}

/// One snapshot as the Rust rules see it.
pub(crate) struct Side {
    pub(crate) symbols: Vec<Symbol>,
    pub(crate) index: HashMap<String, usize>,
    /// Qualified names of the public symbols (public, with every enclosing symbol public too).
    pub(crate) public: HashSet<String>,
    /// Every symbol name in the snapshot, unqualified.
    pub(crate) names: HashSet<String>,
    /// Qualified names of the symbols whose visibility is crate-only (`pub(crate)`).
    pub(crate) internal: HashSet<String>,
    /// Written type of each symbol that has one (fields, constants, statics), by qualified name.
    pub(crate) types: HashMap<String, String>,
    /// Name and written type of each parameter of each function and method, by qualified name.
    pub(crate) params: HashMap<String, Vec<(String, Option<String>)>>,
    /// Written return type of each function and method that declares one, by qualified name.
    pub(crate) returns: HashMap<String, String>,
}
