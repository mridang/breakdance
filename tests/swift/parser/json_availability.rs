//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use super_ast::swift::parser::{adapt, adapt_many};

#[test]
fn deprecation_from_availability() {
    let s = adapt(EXT_GRAPH).unwrap();
    let d = find(&s, "Swift.String.shout()").deprecated.clone().unwrap();
    assert_eq!(d.message.as_deref(), Some("use loud()"));
    assert_eq!(d.since.as_deref(), Some("iOS 15.1"));
    assert!(d.for_removal);
    assert!(
        find(&s, "Swift.String.shout()")
            .ext
            .contains_key("availability")
    );
    let c = adapt(COMPOSE).unwrap();
    assert!(c.symbols.iter().all(|x| x.deprecated.is_none()));
}

#[test]
fn many_merges_two_modules_deterministically() {
    let a = adapt_many(&[COMPOSE, CORE]).unwrap();
    let b = adapt_many(&[COMPOSE, CORE]).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.symbols.len(), 125);
}

#[test]
fn malformed_input_errors() {
    assert!(adapt("not json").is_err());
    assert!(adapt("{}").is_err());
    assert!(adapt_many(&[]).is_err());
    let bad_version = r#"{"metadata":{"formatVersion":{"major":1,"minor":0,"patch":0}},
        "module":{"name":"M"},"symbols":[]}"#;
    assert!(
        adapt(bad_version)
            .unwrap_err()
            .to_string()
            .contains("major version")
    );
}

#[test]
fn unknown_fields_are_tolerated() {
    let g = r#"{"metadata":{"formatVersion":{"major":0,"minor":9,"patch":0},"extra":1},
        "module":{"name":"M","platform":{}},"symbols":[],"relationships":[],"newField":true}"#;
    let s = adapt(g).unwrap();
    assert!(s.symbols.is_empty());
    assert_eq!(s.source.format_version.as_deref(), Some("0.9.0"));
}
