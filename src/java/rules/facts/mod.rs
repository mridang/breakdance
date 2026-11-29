//! The Java facts the breakage rules read, loaded from one snapshot of the IR. These are the
//! derived relations of the Cozo rule set (`pubsym`, `jmem`, `anc`, `canon`) rebuilt over the
//! typed `ir_` tables: a symbol's container is its `parent_name`, its supertypes are the
//! `ir_relation` rows resolved through `ir_type`, and its modifiers are `ir_modifier`.

mod access;
mod graph;
mod load;
mod sql;

use crate::ir::rule::SnapshotPair;
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

/// One symbol of one side, keyed by its qualified name.
#[derive(Debug, Clone)]
pub(crate) struct Sym {
    pub qualified: String,
    pub name: String,
    pub kind: Option<SymbolKind>,
    pub source_kind: String,
    pub visibility: Option<Visibility>,
    /// Qualified name of the containing symbol; `None` for a top-level symbol.
    pub parent: Option<String>,
    pub modifiers: HashSet<Modifier>,
    /// Canonical text of each supertype, in source order.
    pub supers: Vec<String>,
    /// The written type of a field or constant, as the IR keeps it.
    pub type_text: Option<String>,
    /// The written result type of a method; `None` for a symbol with no signature.
    pub returns: Option<String>,
    /// The constant value of a constant, or the annotation default of an element.
    pub value: Option<String>,
    pub file: Option<String>,
    pub line: Option<i64>,
}

/// A member of a container, keyed the way the Cozo `jmem` relation keys it: `sig` is the symbol
/// id after its first `#` (the whole id when there is none), `id` the declaring symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Member {
    pub sig: String,
    pub id: String,
}

/// The facts of one snapshot.
#[derive(Debug, Default)]
pub(crate) struct Side {
    pub(crate) syms: Vec<Sym>,
    pub(crate) index: HashMap<String, usize>,
    pub(crate) children: HashMap<String, Vec<usize>>,
    pub(crate) public: HashSet<String>,
    pub(crate) members: HashMap<String, Vec<Member>>,
    pub(crate) declared: HashMap<(String, String), Vec<String>>,
}

/// Access rank: public > protected > package > private. Used by the narrowing rules.
pub(crate) fn rank(v: Option<Visibility>) -> Option<u8> {
    match v? {
        Visibility::Public => Some(3),
        Visibility::Protected => Some(2),
        Visibility::Internal => Some(1),
        Visibility::Private => Some(0),
    }
}

/// The part of a qualified name after its first `#`, or the whole name when it has none.
pub(crate) fn sig_of(qualified: &str) -> &str {
    match qualified.find('#') {
        Some(at) => &qualified[at + 1..],
        None => qualified,
    }
}

impl Side {
    /// Loads both sides of a pair from one connection.
    pub fn pair(conn: &Connection, pair: SnapshotPair) -> Result<(Side, Side)> {
        Ok((Side::load(conn, pair.old)?, Side::load(conn, pair.new)?))
    }

    /// The symbol with this qualified name, if this side has one (the first, when repeated).
    pub fn get(&self, qualified: &str) -> Option<&Sym> {
        self.index.get(qualified).map(|&i| &self.syms[i])
    }

    /// Public symbols whose every ancestor is public too (`pubsym`).
    pub fn is_public(&self, qualified: &str) -> bool {
        self.public.contains(qualified)
    }

    /// Own members of `container` (symbols whose parent is it), in load order.
    pub fn own_members(&self, container: &str) -> Vec<&Sym> {
        self.children
            .get(container)
            .map(|v| v.iter().map(|&i| &self.syms[i]).collect())
            .unwrap_or_default()
    }
}
