//! The queries a rule makes on a comparison: old members, canonical base names and matched pairs.

use super::comparison::{Comparison, OldMember, Pair, containers};
use super::finding::alias_target;
use super::side::{Side, griffe_kind};
use crate::ir::rule::SnapshotPair;
use crate::ir::schema::{SymbolRow, symbols_of};
use anyhow::Result;
use rusqlite::Connection;

impl Comparison {
    /// Loads both snapshots of a comparison, indexing their symbols by qualified name and id.
    pub fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        let old = Side::new(symbols_of(conn, pair.old)?);
        let new = Side::new(symbols_of(conn, pair.new)?);
        let containers = containers(&old, &new);
        Ok(Comparison {
            old,
            new,
            containers,
        })
    }

    /// Public old members of shared containers, each with its new counterpart if one exists.
    pub fn old_members(&self) -> Vec<OldMember<'_>> {
        self.old
            .symbols
            .iter()
            .enumerate()
            .filter(|(i, _)| self.old.public[*i])
            .filter_map(|(_, s)| {
                let parent = self.old.container_name(s)?;
                if !self.containers.contains(parent) {
                    return None;
                }
                Some(OldMember {
                    old: s,
                    new: self.new.member(&s.qualified_name),
                })
            })
            .collect()
    }

    /// The canonical name of a base written as `text` in `class` (`canon`, as the removed Cozo
    /// rules had it). An
    /// import alias in the class's scope wins and names its resolved target. Otherwise a sibling
    /// symbol of that name in the same scope names itself. Otherwise the text stands.
    pub fn canonical_base(
        &self,
        conn: &Connection,
        old: bool,
        class: &SymbolRow,
        text: &str,
    ) -> Result<String> {
        let side = if old { &self.old } else { &self.new };
        let Some(scope) = side.container_name(class) else {
            return Ok(text.to_string());
        };
        let qualified = format!("{scope}.{text}");
        let Some(symbol) = side.symbol(&qualified) else {
            return Ok(text.to_string());
        };
        if let Some(target) = alias_target(conn, symbol.id)? {
            return Ok(target);
        }
        if symbol.kind.is_some() {
            return Ok(qualified);
        }
        Ok(text.to_string())
    }

    /// Old members that have a new counterpart, both with a Griffe kind.
    pub fn pairs(&self) -> Vec<Pair<'_>> {
        self.old_members()
            .into_iter()
            .filter_map(|m| {
                let new = m.new?;
                Some(Pair {
                    old: m.old,
                    new,
                    go: griffe_kind(m.old.kind)?,
                    gn: griffe_kind(new.kind)?,
                })
            })
            .collect()
    }
}
