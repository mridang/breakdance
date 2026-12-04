//! The two snapshots of one comparison: their containers, members and member pairs.

use super::griffe::Griffe;
use super::member_pair::MemberPair;
use super::parameter_change::ParameterChange;
use super::report::Report;
use super::side::Side;
use crate::ir::rule::{Finding, Rule, SnapshotPair};
use crate::ir::schema::{SymbolRow, attributes_of, symbols_of};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashSet;

/// The two snapshots of one comparison. Its containers are the packages on both sides, and the
/// modules and classes of the same Griffe kind on both sides inside them.
pub struct Comparison {
    old: Side,
    new: Side,
    containers: HashSet<String>,
}

impl Comparison {
    /// Loads both snapshots of a comparison, indexing their symbols by qualified name and id.
    pub fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        let old = Side::new(symbols_of(conn, pair.old)?);
        let new = Side::new(symbols_of(conn, pair.new)?);
        let containers = Self::containers(&old, &new);
        Ok(Comparison {
            old,
            new,
            containers,
        })
    }

    /// The old side of the comparison.
    pub fn old(&self) -> &Side {
        &self.old
    }

    /// The new side of the comparison.
    pub fn new(&self) -> &Side {
        &self.new
    }

    /// Old public members of shared containers that the new side no longer has.
    pub fn removed_members(&self) -> Vec<&SymbolRow> {
        self.public_members()
            .filter(|member| self.new.member(&member.qualified_name).is_none())
            .collect()
    }

    /// Old members that have a new counterpart, both with a Griffe kind.
    pub fn member_pairs(&self) -> Vec<MemberPair<'_>> {
        self.public_members()
            .filter_map(|old| {
                let new = self.new.member(&old.qualified_name)?;
                MemberPair::of(old, new)
            })
            .collect()
    }

    /// The canonical name of a base written as `text` in `class`. An import alias in the class's
    /// scope wins and names its resolved target. Otherwise a sibling symbol of that name in the
    /// same scope names itself. Otherwise the text stands.
    pub fn canonical_base(
        &self,
        conn: &Connection,
        old: bool,
        class: &SymbolRow,
        text: &str,
    ) -> Result<String> {
        let side = if old { &self.old } else { &self.new };
        let Some(scope) = side.container_of(class) else {
            return Ok(text.to_string());
        };
        let qualified = format!("{scope}.{text}");
        let Some(symbol) = side.symbol(&qualified) else {
            return Ok(text.to_string());
        };
        if let Some(target) = Self::alias_target(conn, symbol.id)? {
            return Ok(target);
        }
        if symbol.kind.is_some() {
            return Ok(qualified);
        }
        Ok(text.to_string())
    }

    /// Runs one parameter detail over every function pair and reports each detail against the
    /// new function.
    pub fn parameter_findings(
        &self,
        conn: &Connection,
        rule: &dyn Rule,
        detail: fn(&ParameterChange) -> Vec<String>,
    ) -> Result<Vec<Finding>> {
        let report = Report::of(rule);
        self.member_pairs()
            .into_iter()
            .filter(MemberPair::is_function)
            .map(|pair| -> Result<Vec<Finding>> {
                let change = ParameterChange::load(conn, &pair)?;
                Ok(detail(&change)
                    .iter()
                    .map(|d| report.about(pair.new, d))
                    .collect())
            })
            .collect::<Result<Vec<_>>>()
            .map(|groups| groups.into_iter().flatten().collect())
    }

    /// Public members of the shared containers, on the old side.
    fn public_members(&self) -> impl Iterator<Item = &SymbolRow> {
        self.old.public_symbols().filter(|member| {
            self.old
                .container_of(member)
                .is_some_and(|parent| self.containers.contains(parent))
        })
    }

    /// The containers the diff recurses into, grown from every package both sides share.
    fn containers(old: &Side, new: &Side) -> HashSet<String> {
        let packages: HashSet<String> = old
            .symbols()
            .iter()
            .filter(|s| s.kind == Some(SymbolKind::Package))
            .filter(|s| {
                new.symbol(&s.qualified_name)
                    .is_some_and(|n| n.kind == Some(SymbolKind::Package))
            })
            .map(|s| s.qualified_name.clone())
            .collect();
        Self::grow_containers(old, new, packages)
    }

    /// One round of growing the containers: every module or class of the same Griffe kind on
    /// both sides whose container is already known. Rounds repeat until nothing is added.
    fn grow_containers(old: &Side, new: &Side, known: HashSet<String>) -> HashSet<String> {
        let grown: HashSet<String> = old
            .symbols()
            .iter()
            .filter(|s| {
                old.container_of(s)
                    .is_some_and(|parent| known.contains(parent))
                    && !known.contains(&s.qualified_name)
                    && Self::recurses_into(new, s)
            })
            .map(|s| s.qualified_name.clone())
            .chain(known.iter().cloned())
            .collect();
        if grown.len() == known.len() {
            known
        } else {
            Self::grow_containers(old, new, grown)
        }
    }

    /// Whether the diff recurses into an old symbol: its new counterpart is a module or class of
    /// the same Griffe kind.
    fn recurses_into(new: &Side, symbol: &SymbolRow) -> bool {
        let Some(counterpart) = new.member(&symbol.qualified_name) else {
            return false;
        };
        Griffe::of(symbol.kind)
            .is_some_and(|kind| kind.is_container() && Some(kind) == Griffe::of(counterpart.kind))
    }

    /// The resolved target an import alias symbol records (`ext.alias_of`), if it has one.
    fn alias_target(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
        for attribute in attributes_of(conn, symbol_id)? {
            if attribute.key == "ext.alias_of" {
                return Ok(Some(
                    serde_json::from_str::<String>(&attribute.value).unwrap_or(attribute.value),
                ));
            }
        }
        Ok(None)
    }
}
