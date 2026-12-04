//! Unit tests for `snapshot_builder`, kept beside the code they check.

use super::*;
use crate::model::{Kind, SCHEMA_VERSION, Symbol};
use std::collections::BTreeSet;

/// A class symbol with the given id and name.
fn sym(id: &str, name: &str) -> Symbol {
    Symbol::new(id, Kind::Class, name)
}

/// A note about a symbol with a reason.
fn note(symbol: Option<&str>, reason: &str) -> Unresolved {
    Unresolved {
        symbol: symbol.map(str::to_string),
        reason: reason.into(),
    }
}

#[test]
/// The snapshot carries the language, package, source and schema version it was built with.
fn build_sets_the_header_fields() {
    let source = SourceInfo {
        tool: "javadoc".into(),
        tool_version: Some("21".into()),
        format_version: None,
    };
    let snapshot = SnapshotBuilder::new("java", "com.acme")
        .source(source.clone())
        .build();
    assert_eq!(snapshot.schema_version, SCHEMA_VERSION);
    assert_eq!(snapshot.language, "java");
    assert_eq!(snapshot.package, "com.acme");
    assert_eq!(snapshot.source, source);
}

#[test]
/// Symbols are sorted by id, and symbols with equal ids keep the order they were added in.
fn build_sorts_symbols_by_id_keeping_equal_ids_in_order() {
    let snapshot = SnapshotBuilder::new("java", "")
        .symbols([sym("b", "b"), sym("a", "first"), sym("a", "second")])
        .build();
    let names: Vec<&str> = snapshot.symbols.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["first", "second", "b"]);
}

#[test]
/// Notes are sorted by symbol, with a note that names no symbol first, then by reason.
fn build_sorts_notes_by_symbol_then_reason() {
    let snapshot = SnapshotBuilder::new("java", "")
        .notes([
            note(Some("z"), "r1"),
            note(None, "r2"),
            note(Some("a"), "r3"),
        ])
        .build();
    let symbols: Vec<Option<String>> = snapshot
        .unresolved
        .iter()
        .map(|u| u.symbol.clone())
        .collect();
    assert_eq!(symbols, vec![None, Some("a".into()), Some("z".into())]);
}

#[test]
/// A note that repeats an earlier note's symbol and reason is dropped.
fn build_drops_a_repeated_note() {
    let snapshot = SnapshotBuilder::new("java", "")
        .notes([note(Some("a"), "same"), note(Some("a"), "same")])
        .build();
    assert_eq!(snapshot.unresolved.len(), 1);
}

#[test]
/// A note with the same symbol and a different reason is kept.
fn build_keeps_notes_with_different_reasons() {
    let snapshot = SnapshotBuilder::new("java", "")
        .notes([note(Some("a"), "one"), note(Some("a"), "two")])
        .build();
    assert_eq!(snapshot.unresolved.len(), 2);
}

#[test]
/// The first symbol to claim an id keeps it; each later claim gets the suffix the language
/// supplies, numbered from 2.
fn suffix_duplicates_keeps_the_first_and_suffixes_later_claims() {
    let snapshot = SnapshotBuilder::new("ts", "")
        .symbols([sym("a", "1"), sym("b", "2"), sym("a", "3"), sym("a", "4")])
        .suffix_duplicates(|s, n| format!("{}~{n}", s.id))
        .build();
    let pairs: BTreeSet<(String, String)> = snapshot
        .symbols
        .iter()
        .map(|s| (s.id.clone(), s.name.clone()))
        .collect();
    assert_eq!(
        pairs,
        BTreeSet::from([
            ("a".into(), "1".into()),
            ("a~2".into(), "3".into()),
            ("a~3".into(), "4".into()),
            ("b".into(), "2".into()),
        ])
    );
}

#[test]
/// The suffix is built from the symbol it applies to, so a language can use its kind or name.
fn suffix_duplicates_passes_the_symbol_to_the_suffix() {
    let snapshot = SnapshotBuilder::new("rust", "")
        .symbols([sym("a", "x"), sym("a", "y")])
        .suffix_duplicates(|s, _| format!("{}#{}", s.id, s.name))
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "a#y"]);
}

#[test]
/// Symbols with unique ids are left alone by the suffix.
fn suffix_duplicates_leaves_unique_ids_alone() {
    let snapshot = SnapshotBuilder::new("ts", "")
        .symbols([sym("a", "1"), sym("b", "2")])
        .suffix_duplicates(|_, n| format!("never{n}"))
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b"]);
}

#[test]
/// Keeping duplicate notes leaves every repeat of a note in the snapshot.
fn keep_duplicate_notes_keeps_repeated_notes() {
    let snapshot = SnapshotBuilder::new("dotnet", "")
        .keep_duplicate_notes()
        .notes([note(Some("a"), "same"), note(Some("a"), "same")])
        .build();
    assert_eq!(snapshot.unresolved.len(), 2);
}

#[test]
/// Without keeping duplicate notes, a repeated note is dropped, as before.
fn notes_are_deduplicated_when_duplicates_are_not_kept() {
    let snapshot = SnapshotBuilder::new("dotnet", "")
        .notes([note(Some("a"), "same"), note(Some("a"), "same")])
        .build();
    assert_eq!(snapshot.unresolved.len(), 1);
}

#[test]
/// Dropping later duplicates keeps the first symbol of each id and notes each one dropped.
fn drop_later_duplicates_keeps_the_first_and_notes_each_drop() {
    let snapshot = SnapshotBuilder::new("dotnet", "")
        .keep_duplicate_notes()
        .symbols([sym("a", "1"), sym("b", "2"), sym("a", "3"), sym("a", "4")])
        .drop_later_duplicates("duplicate id")
        .build();
    let names: Vec<&str> = snapshot.symbols.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["1", "2"]);
    assert_eq!(
        snapshot.unresolved,
        vec![
            note(Some("a"), "duplicate id"),
            note(Some("a"), "duplicate id"),
        ]
    );
}

#[test]
/// Without the drop option, a repeated id is suffixed and no note is added, as before.
fn duplicate_ids_are_not_dropped_by_default() {
    let snapshot = SnapshotBuilder::new("ts", "")
        .symbols([sym("a", "1"), sym("a", "2")])
        .suffix_duplicates(|s, n| format!("{}~{n}", s.id))
        .build();
    assert_eq!(snapshot.symbols.len(), 2);
    assert!(snapshot.unresolved.is_empty());
}

#[test]
/// With suffix-only set, a symbol it rejects neither claims an id nor is suffixed.
fn suffix_only_leaves_rejected_symbols_out_of_the_claims() {
    let snapshot = SnapshotBuilder::new("ts", "")
        .symbols([sym("a", "keep"), sym("a", "skip"), sym("a", "tail")])
        .suffix_only(|s| s.name != "skip")
        .suffix_duplicates(|s, n| format!("{}~{n}", s.id))
        .build();
    let pairs: BTreeSet<(String, String)> = snapshot
        .symbols
        .iter()
        .map(|s| (s.name.clone(), s.id.clone()))
        .collect();
    assert_eq!(
        pairs,
        BTreeSet::from([
            ("keep".into(), "a".into()),
            ("skip".into(), "a".into()),
            ("tail".into(), "a~2".into()),
        ])
    );
}

#[test]
/// Without suffix-only, every later claim is suffixed, as before.
fn suffix_only_is_unset_by_default() {
    let snapshot = SnapshotBuilder::new("ts", "")
        .symbols([sym("a", "keep"), sym("a", "skip")])
        .suffix_duplicates(|s, n| format!("{}~{n}", s.id))
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "a~2"]);
}

#[test]
/// Symbols are sorted by the order given, here by name descending.
fn with_symbol_order_sorts_by_the_given_order() {
    let snapshot = SnapshotBuilder::new("php", "")
        .with_symbol_order(|a, b| b.name.cmp(&a.name))
        .symbols([sym("a", "x"), sym("b", "y")])
        .build();
    let names: Vec<&str> = snapshot.symbols.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["y", "x"]);
}

#[test]
/// Without a symbol order, symbols are sorted by id, as before.
fn symbol_order_defaults_to_id_order() {
    let snapshot = SnapshotBuilder::new("php", "")
        .symbols([sym("b", "y"), sym("a", "x")])
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b"]);
}

#[test]
/// Notes are sorted by the order given, here by reason descending.
fn with_note_order_sorts_by_the_given_order() {
    let snapshot = SnapshotBuilder::new("php", "")
        .with_note_order(|a, b| b.reason.cmp(&a.reason))
        .notes([note(Some("a"), "one"), note(Some("a"), "two")])
        .build();
    let reasons: Vec<&str> = snapshot
        .unresolved
        .iter()
        .map(|n| n.reason.as_str())
        .collect();
    assert_eq!(reasons, vec!["two", "one"]);
}

#[test]
/// Without a note order, notes are sorted by symbol and then reason, as before.
fn note_order_defaults_to_symbol_then_reason() {
    let snapshot = SnapshotBuilder::new("php", "")
        .notes([note(Some("a"), "two"), note(Some("a"), "one")])
        .build();
    let reasons: Vec<&str> = snapshot
        .unresolved
        .iter()
        .map(|n| n.reason.as_str())
        .collect();
    assert_eq!(reasons, vec!["one", "two"]);
}

#[test]
/// Keeping order leaves symbols and notes in the order they were added.
fn keep_order_leaves_symbols_and_notes_as_added() {
    let snapshot = SnapshotBuilder::new("go", "")
        .keep_order()
        .symbols([sym("b", "y"), sym("a", "x")])
        .notes([note(Some("z"), "r"), note(Some("a"), "r")])
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    let symbols: Vec<Option<&str>> = snapshot
        .unresolved
        .iter()
        .map(|n| n.symbol.as_deref())
        .collect();
    assert_eq!(ids, vec!["b", "a"]);
    assert_eq!(symbols, vec![Some("z"), Some("a")]);
}

#[test]
/// Without keep-order, symbols are sorted by id, as before.
fn symbols_are_sorted_when_order_is_not_kept() {
    let snapshot = SnapshotBuilder::new("go", "")
        .symbols([sym("b", "y"), sym("a", "x")])
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b"]);
}

#[test]
/// A final pass changes the symbols after they are ordered.
fn map_symbols_runs_after_the_symbols_are_ordered() {
    let snapshot = SnapshotBuilder::new("dotnet", "")
        .symbols([sym("a", "x"), sym("b", "y")])
        .map_symbols(|symbols| symbols.into_iter().rev().collect())
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["b", "a"]);
}

#[test]
/// Without a final pass, the symbols are left as they were ordered.
fn symbols_are_unchanged_without_a_final_pass() {
    let snapshot = SnapshotBuilder::new("dotnet", "")
        .symbols([sym("a", "x"), sym("b", "y")])
        .build();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b"]);
}
