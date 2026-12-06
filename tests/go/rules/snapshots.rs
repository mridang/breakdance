//! Snapshot builders and the single-rule runner shared by the Go rule tests.

use super::*;
use rusqlite::Connection;
use breakdance::ir::rule::{Finding, SnapshotPair};

/// Builds the package symbol that every test snapshot starts with.
pub fn make_package() -> ModelSymbol {
    let mut s = make_symbol("example.com/lib", Kind::Package, None);
    s.parent = None;
    s
}

/// Builds a snapshot holding the package symbol followed by the given symbols.
pub fn make_snapshot(symbols: Vec<ModelSymbol>) -> Snapshot {
    let mut all = vec![make_package()];
    all.extend(symbols);
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "go".into(),
        package: "example.com/lib".into(),
        source: SourceInfo {
            tool: "test".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: all,
        unresolved: vec![],
    }
}

/// Loads two snapshots into an in-memory IR and runs the rule with the given id over them.
pub fn run(id: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    let rule = rules()
        .into_iter()
        .find(|r| r.id() == id)
        .unwrap_or_else(|| panic!("no rule {id}"));
    rule.check(
        &conn,
        SnapshotPair {
            old: old_id,
            new: new_id,
        },
    )
    .unwrap()
}
