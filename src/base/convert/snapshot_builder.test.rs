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
