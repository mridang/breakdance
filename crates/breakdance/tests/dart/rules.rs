//! Breaking-change rule tests for the Dart adapter, through the public rules and IR APIs.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::ir::taxonomy::Code;
use breakdance::languages::dart::rules::rules;
use breakdance::model::{SCHEMA_VERSION, Snapshot, SourceInfo, Symbol};
use rusqlite::Connection;

mod classes;
mod constants_and_visibility;
mod fields;
mod members;
mod parameter_types;
mod parameters;
mod relations;
mod removal;
mod returns;
mod symbols;

pub use symbols::*;

pub fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dart".into(),
        package: "pkg".into(),
        source: SourceInfo {
            tool: "test".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

pub fn run(id: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    let rule = rules()
        .into_iter()
        .find(|r| r.id() == id)
        .unwrap_or_else(|| panic!("no rule {id}"));
    let findings = rule
        .check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap();
    for finding in &findings {
        assert_eq!(finding.facts.missing(), Vec::<&str>::new(), "{id}");
        assert!(rule.codes().contains(&finding.facts.code), "{id}");
    }
    findings
}
