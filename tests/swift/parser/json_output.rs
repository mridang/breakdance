//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use super_ast::swift::parser::adapt;

#[test]
fn location_is_ignored() {
    let mut s = adapt(CORE).unwrap();
    for sym in &mut s.symbols {
        assert!(sym.ext["swift_symbol"]["location"]["uri"].is_string());
        sym.ext.clear();
    }
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("file://"));
}

#[test]
fn output_is_deterministic() {
    assert_eq!(adapt(CORE).unwrap(), adapt(CORE).unwrap());
}
