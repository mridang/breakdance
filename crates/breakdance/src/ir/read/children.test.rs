//! Unit tests for `children`, kept beside the code they check.

use super::*;
use crate::ir::load::load;
use crate::model::{Kind, Snapshot, SourceInfo, Symbol, Visibility};
use rusqlite::Connection;

#[test]
fn rows_are_grouped_by_owner_in_their_order() {
    let rows = vec![(2, 1, 20), (1, 2, 11), (2, 0, 10), (1, 1, 12)];
    let groups = ordered(rows);
    assert_eq!(groups[&1], vec![12, 11]);
    assert_eq!(groups[&2], vec![10, 20]);
}

#[test]
fn a_group_is_sorted_by_its_order_key() {
    let rows = vec![(7, 3), (7, 1), (8, 2)];
    let groups = group(rows, |r| r.0, |r| r.1);
    assert_eq!(groups[&7], vec![(7, 1), (7, 3)]);
    assert_eq!(groups[&8], vec![(8, 2)]);
}

#[test]
fn an_owner_without_rows_has_none() {
    let groups: HashMap<i64, Vec<i64>> = HashMap::new();
    assert!(of(&groups, 42).is_empty());
}

/// A snapshot of `classes` classes with nine public methods each, a parameter and a return type.
fn large_snapshot(classes: usize) -> Snapshot {
    let mut symbols = Vec::new();
    for c in 0..classes {
        let name = format!("Svc{c}");
        let mut class = Symbol::new(name.clone(), Kind::Class, name.clone());
        class.visibility = Visibility::Public;
        symbols.push(class);
        for m in 0..9 {
            let mut method = Symbol::new(format!("{name}.m{m}"), Kind::Method, format!("m{m}"));
            method.parent = Some(name.clone());
            method.visibility = Visibility::Public;
            symbols.push(method);
        }
    }
    Snapshot {
        schema_version: crate::model::SCHEMA_VERSION,
        language: "typescript".into(),
        package: "demo".into(),
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

#[test]
fn reading_a_large_snapshot_does_not_query_per_symbol() {
    let mut conn = Connection::open_in_memory().unwrap();
    let id = load(&mut conn, &large_snapshot(800)).unwrap();
    let started = std::time::Instant::now();
    let read = crate::ir::read::snapshot(&conn, id).unwrap();
    let elapsed = started.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(5),
        "reading 8000 symbols took {elapsed:?}"
    );
    assert_eq!(read.symbols.len(), 8000);
}
