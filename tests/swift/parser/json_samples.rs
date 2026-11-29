//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use serde_json::Value;
use super_ast::model::*;
use super_ast::swift::parser::adapt;

#[test]
fn raw_symbols_relationships_and_module_are_kept_in_ext() {
    let s = adapt(LEAKDEMO).unwrap();
    let raw: Value = serde_json::from_str(LEAKDEMO).unwrap();
    let first = &s.symbols[0];
    assert_eq!(first.ext["swift_graphs"][0]["module"], raw["module"]);
    let sym = s
        .symbols
        .iter()
        .find(|x| x.ext["swift_symbol"]["kind"]["displayName"] == "Structure")
        .unwrap();
    assert!(sym.ext["swift_symbol"]["location"]["position"]["line"].is_number());
    assert!(
        s.symbols
            .iter()
            .any(|x| x.ext.contains_key("swift_relationships"))
    );
}

#[test]
fn compose_counts_and_header() {
    let s = adapt(COMPOSE).unwrap();
    assert_eq!(s.language, "swift");
    assert_eq!(s.package, "TestcontainersCompose");
    assert_eq!(s.source.format_version.as_deref(), Some("0.6.0"));
    assert_eq!(s.symbols.len(), 65);
    assert!(s.unresolved.is_empty());
    let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
    assert_eq!(count(Kind::Class), 2);
    assert_eq!(count(Kind::Struct), 1);
    assert_eq!(count(Kind::Enum), 2);
    assert_eq!(count(Kind::EnumCase), 5);
    assert_eq!(count(Kind::Constructor), 5);
    assert_eq!(count(Kind::Property), 29);
    assert_eq!(count(Kind::Method), 21);
    let ids: Vec<&str> = s.symbols.iter().map(|x| x.id.as_str()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
    assert!(
        s.symbols
            .iter()
            .all(|x| !x.ext["usr"].as_str().unwrap().is_empty())
    );
    assert!(s.symbols.iter().all(|x| !x.id.starts_with("s:")));
}

#[test]
fn core_counts() {
    let s = adapt(CORE).unwrap();
    assert_eq!(s.package, "TestcontainersCore");
    assert_eq!(s.symbols.len(), 60);
    assert_eq!(
        s.symbols
            .iter()
            .filter(|x| x.kind == Kind::Function)
            .count(),
        4
    );
    assert_eq!(
        s.symbols
            .iter()
            .filter(|x| x.kind == Kind::Constant)
            .count(),
        1
    );
    assert_eq!(
        s.symbols
            .iter()
            .filter(|x| x.kind == Kind::EnumCase)
            .count(),
        8
    );
}
