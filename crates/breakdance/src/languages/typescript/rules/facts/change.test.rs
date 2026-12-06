//! Unit tests for `change`, kept beside the code they check.

use super::*;
use crate::ir::load::load;
use crate::ir::rule::SnapshotPair;
use crate::model::{
    Kind, Param, ParamKind, Signature, Snapshot, SourceInfo, Symbol, TypeRef, Visibility,
};
use rusqlite::Connection;

fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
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

/// A public method `Store.put` with one parameter of type `ty`, under its overload id.
fn overload(ty: &str) -> Symbol {
    let id = format!("Store.put({ty})");
    let mut s = Symbol::new(id, Kind::Method, "put");
    s.parent = Some("Store".into());
    s.visibility = Visibility::Public;
    s.signature = Some(Signature {
        params: vec![Param {
            name: "value".into(),
            kind: ParamKind::Positional,
            ty: Some(TypeRef::text(ty)),
            optional: false,
            default: None,
        }],
        returns: Some(TypeRef::text("void")),
        throws: vec![],
    });
    s
}

fn class() -> Symbol {
    let mut s = Symbol::new("Store", Kind::Class, "Store");
    s.visibility = Visibility::Public;
    s
}

#[test]
fn an_overload_is_paired_with_the_overload_of_its_own_signature() {
    let mut conn = Connection::open_in_memory().unwrap();
    let same = vec![class(), overload("string"), overload("number")];
    let old = load(&mut conn, &snapshot(same.clone())).unwrap();
    let new = load(&mut conn, &snapshot(same)).unwrap();
    let change = Change::load(&conn, SnapshotPair { old, new }).unwrap();
    let pairs = change.paired();
    let methods: Vec<_> = pairs
        .iter()
        .filter(|p| p.old.is_kind(crate::ir::vocab::SymbolKind::Method))
        .collect();
    assert_eq!(methods.len(), 2);
    assert!(
        methods
            .iter()
            .all(|p| p.old.qualified() == p.new.qualified())
    );
}

#[test]
fn pairing_a_large_snapshot_does_not_rescan_it_per_member() {
    let mut symbols = Vec::new();
    for c in 0..800 {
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
    let mut conn = Connection::open_in_memory().unwrap();
    let old = load(&mut conn, &snapshot(symbols.clone())).unwrap();
    let new = load(&mut conn, &snapshot(symbols)).unwrap();
    let change = Change::load(&conn, SnapshotPair { old, new }).unwrap();
    let started = std::time::Instant::now();
    let pairs = change.paired();
    let removed = change.removed_members();
    let elapsed = started.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(5),
        "pairing 8000 members took {elapsed:?}"
    );
    assert_eq!(pairs.len(), 8000);
    assert!(removed.is_empty());
}
