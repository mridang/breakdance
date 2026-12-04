//! Collects the symbols and notes of one snapshot and builds the [`Snapshot`].
//!
//! The builder applies the rules every snapshot shares. The first symbol to claim an id keeps it,
//! and each later symbol that claims the same id is given a suffix the language supplies (see
//! [`SnapshotBuilder::suffix_duplicates`]). Symbols are then sorted by id, and notes by symbol and
//! then reason, keeping the input order for equal keys. A note that repeats an earlier note's
//! symbol and reason is dropped.
//!
//! Each rule has an opt-in option for a language whose rules differ, and the default is unchanged
//! when none is set: [`SnapshotBuilder::keep_duplicate_notes`],
//! [`SnapshotBuilder::drop_later_duplicates`], [`SnapshotBuilder::suffix_only`],
//! [`SnapshotBuilder::with_symbol_order`], [`SnapshotBuilder::with_note_order`],
//! [`SnapshotBuilder::keep_order`] and [`SnapshotBuilder::map_symbols`].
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
use std::cmp::Ordering;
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
    /// The order symbols are sorted in when the snapshot is built. Defaults to id order.
    symbol_order: fn(&Symbol, &Symbol) -> Ordering,
    /// The order notes are sorted in when the snapshot is built. Defaults to symbol, then reason.
    note_order: fn(&Unresolved, &Unresolved) -> Ordering,
    /// Whether symbols and notes keep the order they were added in, rather than being sorted.
    keep_order: bool,
    /// Whether notes that repeat an earlier note's symbol and reason are kept.
    keep_duplicate_notes: bool,
    /// The only symbols a duplicate id is suffixed on. When unset, every later claim is suffixed.
    suffixed_when: Option<fn(&Symbol) -> bool>,
    /// A final pass over the symbols, applied after they are ordered.
    final_pass: Option<fn(Vec<Symbol>) -> Vec<Symbol>>,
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
            symbol_order: |a, b| a.id.cmp(&b.id),
            note_order: |a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)),
            keep_order: false,
            keep_duplicate_notes: false,
            suffixed_when: None,
            final_pass: None,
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

    /// This snapshot with notes that repeat an earlier note's symbol and reason kept, rather than
    /// dropped. Dotnet and Java need this.
    pub fn keep_duplicate_notes(self) -> Self {
        Self {
            keep_duplicate_notes: true,
            ..self
        }
    }

    /// This snapshot with every symbol that repeats an earlier symbol's id removed. The first
    /// symbol of an id is kept, and each removed symbol adds a note that names its id with
    /// `reason`. Those notes are deduplicated like any other unless
    /// [`SnapshotBuilder::keep_duplicate_notes`] is set. Dotnet needs this instead of suffixing.
    pub fn drop_later_duplicates(self, reason: &str) -> Self {
        let later: BTreeSet<usize> = Self::claimants(&self.symbols, |_| true)
            .into_iter()
            .filter(|(_, n)| *n > 0)
            .map(|(at, _)| at)
            .collect();
        let dropped: Vec<Unresolved> = later
            .iter()
            .map(|at| Unresolved {
                symbol: Some(self.symbols[*at].id.clone()),
                reason: reason.to_string(),
            })
            .collect();
        Self {
            symbols: self
                .symbols
                .into_iter()
                .enumerate()
                .filter(|(at, _)| !later.contains(at))
                .map(|(_, s)| s)
                .collect(),
            notes: self.notes.into_iter().chain(dropped).collect(),
            ..self
        }
    }

    /// This snapshot where only the symbols `when` accepts take part in duplicate-id suffixing.
    /// The other symbols keep their ids, even when they repeat one. TypeScript suffixes only the
    /// claimed symbols, so it sets this. Set it before
    /// [`SnapshotBuilder::suffix_duplicates`] is called.
    pub fn suffix_only(self, when: fn(&Symbol) -> bool) -> Self {
        Self {
            suffixed_when: Some(when),
            ..self
        }
    }

    /// This snapshot with symbols sorted by `order` rather than by id. Symbols that compare equal
    /// keep the order they were added in. PHP sets this for its tie-break.
    pub fn with_symbol_order(self, order: fn(&Symbol, &Symbol) -> Ordering) -> Self {
        Self {
            symbol_order: order,
            ..self
        }
    }

    /// This snapshot with notes sorted by `order` rather than by symbol and reason. Notes that
    /// compare equal keep the order they were added in. PHP sets this for its tie-break.
    pub fn with_note_order(self, order: fn(&Unresolved, &Unresolved) -> Ordering) -> Self {
        Self {
            note_order: order,
            ..self
        }
    }

    /// This snapshot with symbols and notes kept in the order they were added, and not re-sorted.
    /// Go and Rust need this. Repeated notes are still dropped.
    pub fn keep_order(self) -> Self {
        Self {
            keep_order: true,
            ..self
        }
    }

    /// This snapshot with a final pass over its symbols, run after they are ordered. Dotnet uses it
    /// to number its enum members.
    pub fn map_symbols(self, pass: fn(Vec<Symbol>) -> Vec<Symbol>) -> Self {
        Self {
            final_pass: Some(pass),
            ..self
        }
    }

    /// This snapshot with every symbol that repeats an earlier symbol's id given a new id. The
    /// first symbol of an id keeps it. Each later one gets the id `suffix` returns for it, where
    /// the argument is its ordinal among the symbols that claim the id, counting from 2. A
    /// suffixed id that equals another symbol's own id is not checked. When
    /// [`SnapshotBuilder::suffix_only`] is set, only the symbols it accepts claim an id.
    pub fn suffix_duplicates(self, suffix: impl Fn(&Symbol, usize) -> String) -> Self {
        let ids: BTreeMap<usize, String> = Self::claimants(&self.symbols, |s| {
            self.suffixed_when.is_none_or(|when| when(s))
        })
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(at, n)| (at, suffix(&self.symbols[at], n + 1)))
        .collect();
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

    /// The claims the symbols `eligible` admits make on their ids, as pairs of a symbol's index and
    /// its ordinal. The first claim of an id has ordinal 0, and each later claim, in input order,
    /// has the next one.
    fn claimants(symbols: &[Symbol], eligible: impl Fn(&Symbol) -> bool) -> Vec<(usize, usize)> {
        let claims: Vec<(&str, usize)> = symbols
            .iter()
            .enumerate()
            .filter(|(_, s)| eligible(s))
            .map(|(at, s)| (s.id.as_str(), at))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        claims
            .chunk_by(|a, b| a.0 == b.0)
            .flat_map(|run| run.iter().enumerate().map(|(n, (_, at))| (*at, n)))
            .collect()
    }

    /// The snapshot built from what the builder holds. Symbols are sorted by id and notes by symbol
    /// and reason, keeping the order they were added in for equal keys. Notes that repeat an
    /// earlier note's symbol and reason are dropped. Each option set on the builder changes one of
    /// these steps.
    pub fn build(self) -> Snapshot {
        let notes = if self.keep_duplicate_notes {
            self.notes
        } else {
            Self::first_of_each(self.notes)
        };
        let symbols = if self.keep_order {
            self.symbols
        } else {
            Self::ordered(self.symbols, self.symbol_order)
        };
        let notes = if self.keep_order {
            notes
        } else {
            Self::ordered(notes, self.note_order)
        };
        let symbols = match self.final_pass {
            Some(pass) => pass(symbols),
            None => symbols,
        };
        Snapshot {
            schema_version: SCHEMA_VERSION,
            language: self.language,
            package: self.package,
            source: self.source,
            symbols,
            unresolved: notes,
        }
    }

    /// The items sorted by `order`, with items that compare equal kept in the order they were
    /// added.
    fn ordered<T>(items: Vec<T>, order: fn(&T, &T) -> Ordering) -> Vec<T> {
        items
            .into_iter()
            .enumerate()
            .map(|(at, item)| Ranked { at, item, order })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|ranked| ranked.item)
            .collect()
    }

    /// The notes with each repeat of an earlier note's symbol and reason removed, keeping the rest
    /// in the order they were added.
    fn first_of_each(notes: Vec<Unresolved>) -> Vec<Unresolved> {
        let first: BTreeSet<usize> = notes
            .iter()
            .enumerate()
            .rev()
            .map(|(at, n)| ((n.symbol.clone(), n.reason.clone()), at))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect();
        notes
            .into_iter()
            .enumerate()
            .filter(|(at, _)| first.contains(at))
            .map(|(_, n)| n)
            .collect()
    }
}

/// An item with its input position and the order it sorts by. Ties fall back to the position, so a
/// set of these holds the items in a stable order.
struct Ranked<T> {
    /// The position the item was added at.
    at: usize,
    /// The item.
    item: T,
    /// The order the items sort by.
    order: fn(&T, &T) -> Ordering,
}

impl<T> PartialEq for Ranked<T> {
    /// Two entries are equal when they sort the same way.
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T> Eq for Ranked<T> {}

impl<T> PartialOrd for Ranked<T> {
    /// The order of two entries, which is always total.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Ranked<T> {
    /// The item order, then the input position.
    fn cmp(&self, other: &Self) -> Ordering {
        (self.order)(&self.item, &other.item).then(self.at.cmp(&other.at))
    }
}

#[cfg(test)]
#[path = "snapshot_builder.test.rs"]
mod tests;
