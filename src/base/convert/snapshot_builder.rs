//! Collects the symbols and notes of one snapshot and builds the [`Snapshot`].
//!
//! The builder applies the rules every snapshot shares. The first symbol to claim an id keeps it,
//! and each later symbol that claims the same id is given a suffix the language supplies (see
//! [`SnapshotBuilder::suffix_duplicates`]). Symbols are then sorted by id, and notes by symbol and
//! then reason, keeping the input order for equal keys. A note that repeats an earlier note's
//! symbol and reason is dropped.
//!
//! Migration, per language, replaces the final assembly of the snapshot in:
//! - `typescript/convert.rs`: `settle`, `suffixed`, `sorted_by` and the `Snapshot` literal in
//!   `snapshot`.
//! - `rust/convert.rs`: `suffixed_ids` (with `#kind`) and the `BTreeMap` sorts in `adapt`.
//! - `swift/convert.rs`: `number`, `first_of`, `finish_symbols` and `dedup_supertypes`.
//! - `java/convert.rs`: `ordered_by` and the `Snapshot` literal in `snapshot`.
//! - `dart/convert.rs`, `dotnet/convert.rs`, `go/convert.rs`, `ruby/convert.rs` and
//!   `php/convert.rs` (`sort_symbols`, `sort_unresolved`): the stable sorts and the `Snapshot`
//!   literal.

use crate::model::{SCHEMA_VERSION, Snapshot, SourceInfo, Symbol, Unresolved};
use std::collections::{BTreeMap, BTreeSet};

/// The symbols and notes of one snapshot, collected before the snapshot is built.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotBuilder {
    /// The language the snapshot is for, such as `java`.
    language: String,
    /// The package, crate, module or assembly the snapshot describes.
    package: String,
    /// The tool that produced the input.
    source: SourceInfo,
    /// The symbols, in the order they were added.
    symbols: Vec<Symbol>,
    /// The notes, in the order they were added.
    notes: Vec<Unresolved>,
}

impl SnapshotBuilder {
    /// An empty snapshot for a language and package, with an unnamed source.
    pub fn new(language: &str, package: &str) -> Self {
        Self {
            language: language.to_string(),
            package: package.to_string(),
            source: SourceInfo {
                tool: String::new(),
                tool_version: None,
                format_version: None,
            },
            symbols: vec![],
            notes: vec![],
        }
    }

    /// This snapshot with the tool that produced its input recorded.
    pub fn source(self, source: SourceInfo) -> Self {
        Self { source, ..self }
    }

    /// This snapshot with more symbols added after the ones it holds.
    pub fn symbols(self, symbols: impl IntoIterator<Item = Symbol>) -> Self {
        Self {
            symbols: self.symbols.into_iter().chain(symbols).collect(),
            ..self
        }
    }

    /// This snapshot with more notes added after the ones it holds.
    pub fn notes(self, notes: impl IntoIterator<Item = Unresolved>) -> Self {
        Self {
            notes: self.notes.into_iter().chain(notes).collect(),
            ..self
        }
    }

    /// This snapshot with every symbol that repeats an earlier symbol's id given a new id. The
    /// first symbol of an id keeps it. Each later one gets the id `suffix` returns for it, where
    /// the argument is its ordinal among the symbols that claim the id, counting from 2. A
    /// suffixed id that equals another symbol's own id is not checked.
    pub fn suffix_duplicates(self, suffix: impl Fn(&Symbol, usize) -> String) -> Self {
        let ids = Self::final_ids(&self.symbols, &suffix);
        Self {
            symbols: self
                .symbols
                .into_iter()
                .enumerate()
                .map(|(at, s)| Symbol {
                    id: ids.get(&at).cloned().unwrap_or_else(|| s.id.clone()),
                    ..s
                })
                .collect(),
            ..self
        }
    }

    /// The new id of every symbol that changes, by its index in `symbols`. The symbols are walked
    /// in id order with the input position as the tie-break, so the first claim of an id is the
    /// one that keeps it.
    fn final_ids(
        symbols: &[Symbol],
        suffix: &impl Fn(&Symbol, usize) -> String,
    ) -> BTreeMap<usize, String> {
        let claims: BTreeSet<(&str, usize)> = symbols
            .iter()
            .enumerate()
            .map(|(at, s)| (s.id.as_str(), at))
            .collect();
        let claims: Vec<(&str, usize)> = claims.into_iter().collect();
        claims
            .chunk_by(|a, b| a.0 == b.0)
            .flat_map(|run| {
                run.iter().enumerate().map(move |(n, (id, at))| {
                    let id = if n == 0 {
                        id.to_string()
                    } else {
                        suffix(&symbols[*at], n + 1)
                    };
                    (*at, id)
                })
            })
            .filter(|(at, id)| symbols[*at].id != *id)
            .collect()
    }

    /// The snapshot built from what the builder holds. Symbols are sorted by id and notes by
    /// symbol and reason, keeping the order they were added in for equal keys. Notes that repeat
    /// an earlier note's symbol and reason are dropped.
    pub fn build(self) -> Snapshot {
        Snapshot {
            schema_version: SCHEMA_VERSION,
            language: self.language,
            package: self.package,
            source: self.source,
            symbols: Self::stable(self.symbols, |s| s.id.clone()),
            unresolved: Self::distinct(self.notes),
        }
    }

    /// The items sorted by key, with equal keys in their original order.
    fn stable<T, K: Ord>(items: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
        items
            .into_iter()
            .enumerate()
            .map(|(at, item)| ((key(&item), at), item))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect()
    }

    /// The notes sorted by symbol and then reason, keeping the first note of each pair.
    fn distinct(notes: Vec<Unresolved>) -> Vec<Unresolved> {
        notes
            .into_iter()
            .rev()
            .map(|n| ((n.symbol.clone(), n.reason.clone()), n))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect()
    }
}

#[cfg(test)]
#[path = "snapshot_builder.test.rs"]
mod tests;
