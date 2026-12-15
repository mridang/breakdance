//! Unit tests for `symbols`, kept beside the code they check.

use super::*;
use crate::adapters::InputFormat;
use crate::model::{Snapshot, SourceInfo};

/// A snapshot whose three symbols have a full location, a file-only location and none, and
/// whose fourth shares the first one's file.
fn located() -> Snapshot {
    let at = |id: &str, location: Option<Location>| Symbol {
        location,
        ..Symbol::new(id, Kind::Function, id)
    };
    Snapshot {
        schema_version: 1,
        language: "go".into(),
        package: "p".into(),
        source: SourceInfo {
            tool: "t".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: vec![
            at(
                "p.A",
                Some(Location {
                    linked: false,
                    file: "a.go".into(),
                    line: Some(3),
                }),
            ),
            at(
                "p.B",
                Some(Location {
                    linked: false,
                    file: "README.md".into(),
                    line: None,
                }),
            ),
            at("p.C", None),
            at(
                "p.D",
                Some(Location {
                    linked: false,
                    file: "a.go".into(),
                    line: Some(9),
                }),
            ),
        ],
        unresolved: vec![],
    }
}

#[test]
fn symbols_round_trip_with_a_location_a_file_only_location_and_none() {
    let snap = located();
    let mut store = Store::in_memory().unwrap();
    let id = store.put(&snap, InputFormat::Html, &[]).unwrap();
    assert_eq!(store.read_symbols(id).unwrap(), snap.symbols);
}

#[test]
fn each_file_is_stored_once_per_revision() {
    let snap = located();
    let mut store = Store::in_memory().unwrap();
    let first = store.put(&snap, InputFormat::Html, &[]).unwrap();
    let second = store.put(&snap, InputFormat::Html, &[]).unwrap();
    let files: i64 = store
        .conn
        .query_row("SELECT COUNT(*) FROM source_file", [], |row| row.get(0))
        .unwrap();
    assert_eq!(files, 4);
    assert_eq!(store.read_symbols(first).unwrap(), snap.symbols);
    assert_eq!(store.read_symbols(second).unwrap(), snap.symbols);
}
