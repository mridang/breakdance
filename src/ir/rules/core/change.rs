//! A change between two snapshots: the old side, the new side, and the symbols they share.

use super::param::Param;
use super::side::Side;
use super::symbol::Symbol;
use super::type_param::TypeParam;
use crate::ir::rule::SnapshotPair;
use anyhow::Result;
use rusqlite::Connection;

/// The old and the new snapshot of one comparison.
pub(crate) struct Change {
    old: Side,
    new: Side,
}

impl Change {
    /// Loads both snapshots of the pair.
    pub(crate) fn load(conn: &Connection, pair: SnapshotPair) -> Result<Change> {
        Ok(Change {
            old: Side::load(conn, pair.old)?,
            new: Side::load(conn, pair.new)?,
        })
    }

    /// The snapshot before the change.
    pub(crate) fn old(&self) -> &Side {
        &self.old
    }

    /// The snapshot after the change.
    pub(crate) fn new(&self) -> &Side {
        &self.new
    }

    /// Every public symbol that exists in both snapshots, paired by qualified name.
    pub(crate) fn public_pairs(&self) -> Vec<SymbolPair<'_>> {
        self.old
            .symbols()
            .iter()
            .filter(|o| self.old.is_public(o.qualified()) && self.new.is_public(o.qualified()))
            .filter_map(|o| {
                self.new
                    .get(o.qualified())
                    .map(|n| SymbolPair { old: o, new: n })
            })
            .collect()
    }

    /// Every old symbol that `keep` accepts and that the new snapshot still declares, paired by
    /// qualified name and in qualified-name order.
    pub(crate) fn pairs_by_name(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<SymbolPair<'_>> {
        self.old
            .symbols_by_name()
            .into_iter()
            .filter(|o| keep(o))
            .filter_map(|o| {
                self.new
                    .get(o.qualified())
                    .map(|n| SymbolPair { old: o, new: n })
            })
            .collect()
    }

    /// Every old symbol that the new snapshot no longer declares, in qualified-name order.
    pub(crate) fn removed_by_name(&self) -> Vec<&Symbol> {
        self.old
            .symbols_by_name()
            .into_iter()
            .filter(|o| !self.new.declares(o.qualified()))
            .collect()
    }

    /// Every new symbol that the old snapshot did not declare, in qualified-name order.
    pub(crate) fn added_by_name(&self) -> Vec<&Symbol> {
        self.new
            .symbols_by_name()
            .into_iter()
            .filter(|n| !self.old.declares(n.qualified()))
            .collect()
    }
}

/// One symbol as it was in the old snapshot and as it is in the new one.
#[derive(Clone, Copy)]
pub(crate) struct SymbolPair<'a> {
    /// The symbol in the old snapshot.
    pub(crate) old: &'a Symbol,
    /// The symbol in the new snapshot.
    pub(crate) new: &'a Symbol,
}

impl<'a> SymbolPair<'a> {
    /// Whether the two symbols have different source kinds, such as function and struct.
    pub(crate) fn source_kind_changed(self) -> bool {
        self.old.source_kind() != self.new.source_kind()
    }

    /// Whether the two symbols have the same source kind.
    pub(crate) fn same_source_kind(self) -> bool {
        self.old.source_kind() == self.new.source_kind()
    }

    /// The source kinds as `old -> new`.
    pub(crate) fn kind_transition(self) -> String {
        format!("{} -> {}", self.old.source_kind(), self.new.source_kind())
    }

    /// Whether the declared type differs between the two symbols.
    pub(crate) fn type_changed(self) -> bool {
        self.old.type_text() != self.new.type_text()
    }

    /// Whether the old symbol was a type alias and the new one is a defined type.
    pub(crate) fn alias_became_defined(self) -> bool {
        self.old.is_alias() && !self.new.is_alias()
    }

    /// The type change as text: a defined type when an alias became one, else `old -> new`.
    pub(crate) fn type_transition(self) -> String {
        if self.alias_became_defined() {
            format!(
                "alias of {} -> defined type {}",
                self.old.written_type(),
                self.new.written_type()
            )
        } else {
            format!("{} -> {}", self.old.written_type(), self.new.written_type())
        }
    }

    /// Whether both symbols record a value and the values differ.
    pub(crate) fn value_changed(self) -> bool {
        matches!((self.old.value(), self.new.value()), (Some(o), Some(n)) if o != n)
    }

    /// The constant values as `old -> new`, an empty string standing in for a missing value.
    pub(crate) fn value_transition(self) -> String {
        format!(
            "{} -> {}",
            self.old.value().unwrap_or(""),
            self.new.value().unwrap_or("")
        )
    }

    /// The return type change as `old -> new`, or `old -> (none)` when the new one has none.
    /// Returns nothing when the old symbol had no return type or the return type did not change.
    pub(crate) fn return_change(self) -> Option<String> {
        let before = self.old.returns()?;
        match self.new.returns() {
            Some(after) if after != before => Some(format!("{before} -> {after}")),
            None => Some(format!("{before} -> (none)")),
            Some(_) => None,
        }
    }

    /// Whether the new symbol carries the modifier keyword and the old one did not.
    pub(crate) fn gained_modifier(self, word: &str) -> bool {
        !self.old.has_modifier(word) && self.new.has_modifier(word)
    }

    /// Whether exactly one of the two symbols carries the modifier keyword.
    pub(crate) fn toggled_modifier(self, word: &str) -> bool {
        self.old.has_modifier(word) != self.new.has_modifier(word)
    }

    /// Whether both symbols have a signature and their return types differ.
    pub(crate) fn returns_differ(self) -> bool {
        self.old.has_signature()
            && self.new.has_signature()
            && self.old.returns() != self.new.returns()
    }

    /// Whether the supertypes of the two symbols differ.
    pub(crate) fn supertypes_changed(self) -> bool {
        self.old.shape().supertypes() != self.new.shape().supertypes()
    }

    /// Whether the names or the number of the type parameters differ.
    pub(crate) fn type_param_names_changed(self) -> bool {
        self.old.shape().type_param_names() != self.new.shape().type_param_names()
    }

    /// The new type parameters that gained a bound, each matched by position to an old one of the
    /// same name. Nothing is returned when the number of type parameters changed.
    pub(crate) fn added_bounds(self) -> Vec<&'a TypeParam> {
        let (before, after) = (
            self.old.shape().type_params(),
            self.new.shape().type_params(),
        );
        if before.len() != after.len() {
            return Vec::new();
        }
        before
            .iter()
            .zip(after)
            .filter(|(b, a)| b.name() == a.name() && a.gained_bound_over(b))
            .map(|(_, a)| a)
            .collect()
    }

    /// Each old parameter, in order, with the new parameter of the same name when there is one.
    pub(crate) fn params_from_old(self) -> Vec<(&'a Param, Option<&'a Param>)> {
        self.old
            .params()
            .iter()
            .map(|b| (b, self.new.param_named(b.name())))
            .collect()
    }

    /// Each new parameter, in order, with the old parameter of the same name when there is one.
    pub(crate) fn params_from_new(self) -> Vec<(Option<&'a Param>, &'a Param)> {
        self.new
            .params()
            .iter()
            .map(|a| (self.old.param_named(a.name()), a))
            .collect()
    }
}

#[cfg(test)]
#[path = "change.test.rs"]
mod tests;
