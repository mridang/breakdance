//! One snapshot as the Rust rules see it: its symbols, indexed by qualified name.

use std::collections::{HashMap, HashSet};

use crate::ir::schema::symbols_of;
use anyhow::Result;
use rusqlite::Connection;

use super::{AttributeQuery, ModifierQuery, PublicTree, RelationQuery, RowsBySymbol, Symbol};

/// The per-symbol rows of one snapshot, read once before its symbols are built.
pub struct SideRows {
    modifiers: RowsBySymbol<String>,
    attributes: RowsBySymbol<(String, String)>,
    relations: RowsBySymbol<(String, String)>,
}

impl SideRows {
    /// Reads the modifiers, attributes and relations of every symbol of the snapshot.
    pub fn fetch(conn: &Connection, snapshot: i64) -> Result<SideRows> {
        Ok(SideRows {
            modifiers: ModifierQuery::fetch(conn, snapshot)?,
            attributes: AttributeQuery::fetch(conn, snapshot)?,
            relations: RelationQuery::fetch(conn, snapshot)?,
        })
    }

    /// The modifier words of one symbol, in position order.
    pub fn modifiers_of(&self, symbol: i64) -> Vec<String> {
        self.modifiers.of(symbol)
    }

    /// The attributes of one symbol.
    pub fn attributes_of(&self, symbol: i64) -> Vec<(String, String)> {
        self.attributes.of(symbol)
    }

    /// The `(relation word, written type)` pairs of one symbol, in position order.
    pub fn relations_of(&self, symbol: i64) -> Vec<(String, String)> {
        self.relations.of(symbol)
    }
}

/// One snapshot: every symbol with the facts the rules compare, and the names they are found by.
pub struct Side {
    symbols: Vec<Symbol>,
    index: HashMap<String, usize>,
    names: HashSet<String>,
}

impl Side {
    /// Loads one snapshot from the database into the facts the rules compare.
    pub fn load(conn: &Connection, snapshot: i64) -> Result<Side> {
        let rows = symbols_of(conn, snapshot)?;
        let tree = PublicTree::new(&rows);
        let side_rows = SideRows::fetch(conn, snapshot)?;
        let symbols = rows
            .iter()
            .map(|row| Symbol::load(conn, row, tree.is_public(row.id), &side_rows))
            .collect::<Result<Vec<Symbol>>>()?;
        let index = symbols
            .iter()
            .enumerate()
            .map(|(place, symbol)| (symbol.qualified().to_string(), place))
            .collect();
        let names = symbols.iter().map(|s| s.name().to_string()).collect();
        Ok(Side {
            symbols,
            index,
            names,
        })
    }

    /// Every symbol of the snapshot, in snapshot order.
    pub fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    /// The symbol with this qualified name, when the snapshot has one.
    pub fn symbol(&self, qualified: &str) -> Option<&Symbol> {
        self.index.get(qualified).map(|&place| &self.symbols[place])
    }

    /// Whether the snapshot has a symbol with this qualified name.
    pub fn contains(&self, qualified: &str) -> bool {
        self.index.contains_key(qualified)
    }

    /// Whether any symbol of the snapshot has this unqualified name.
    pub fn has_name(&self, name: &str) -> bool {
        self.names.contains(name)
    }
}
