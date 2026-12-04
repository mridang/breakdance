//! One loaded side of a comparison: its symbols, public set, method sets and lookups.

use super::public::public_ids;
use super::query::{alias_ids, param_rows, signature_rows, symbol_rows};
use super::symbol::Symbol;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{BTreeSet, HashMap, HashSet};

pub(crate) struct Side {
    pub(crate) symbols: Vec<Symbol>,
    pub(crate) index: HashMap<String, usize>,
    pub(crate) public: HashSet<String>,
    pub(crate) methods: HashMap<String, BTreeSet<String>>,
}

impl Side {
    pub(crate) fn load(conn: &Connection, snapshot: i64) -> Result<Side> {
        let rows = symbol_rows(conn, snapshot)?;
        let returns = signature_rows(conn, snapshot)?;
        let mut params = param_rows(conn, snapshot)?;
        let aliases = alias_ids(conn, snapshot)?;
        let public_ids = public_ids(&rows);

        let mut side = Side {
            symbols: Vec::with_capacity(rows.len()),
            index: HashMap::with_capacity(rows.len()),
            public: HashSet::new(),
            methods: HashMap::new(),
        };
        for row in rows {
            if row.source_kind == "method" {
                if let Some(container) = &row.parent_name {
                    side.methods
                        .entry(container.clone())
                        .or_default()
                        .insert(row.name.clone());
                }
            }
            if public_ids.contains(&row.id) {
                side.public.insert(row.qualified.clone());
            }
            let signature = returns.get(&row.id);
            side.index.insert(row.qualified.clone(), side.symbols.len());
            side.symbols.push(Symbol {
                callable: signature.is_some(),
                alias: aliases.contains(&row.id),
                returns: signature.cloned().flatten(),
                params: params.remove(&row.id).unwrap_or_default(),
                qualified: row.qualified,
                kind: row.kind,
                source_kind: row.source_kind,
                value: row.value.filter(|v| !v.is_empty()),
                type_text: row.type_text,
                file: row.file,
                line: row.line,
            });
        }
        Ok(side)
    }

    pub(crate) fn get(&self, qualified: &str) -> Option<&Symbol> {
        self.index.get(qualified).map(|&i| &self.symbols[i])
    }

    pub(crate) fn implements(&self, t: &str, i: &str) -> bool {
        match self.methods.get(i) {
            None => true,
            Some(required) => {
                let have = self.methods.get(t);
                required
                    .iter()
                    .all(|name| have.is_some_and(|h| h.contains(name)))
            }
        }
    }
}
