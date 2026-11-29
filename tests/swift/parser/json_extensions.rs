//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use super_ast::swift::parser::adapt_many;

#[test]
fn adapt_many_merges_extension_graph() {
    let s = adapt_many(&[COMPOSE, EXT_GRAPH]).unwrap();
    assert_eq!(s.package, "TestcontainersCompose");
    assert_eq!(s.symbols.len(), 66);
    let m = find(&s, "Swift.String.shout()");
    assert_eq!(m.parent, None);
    assert_eq!(m.ext["container"], "Swift.String");
    assert_eq!(m.ext["extended_module"], "Swift");
    assert_eq!(
        m.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
        "String"
    );
    assert!(
        s.unresolved
            .iter()
            .any(|u| u.reason.contains("skipped 1 synthesized"))
    );
    assert!(s.symbols.iter().all(|x| !x.id.contains("hashValue")));
    let again = adapt_many(&[COMPOSE, EXT_GRAPH, EXT_GRAPH]).unwrap();
    assert_eq!(again.symbols.len(), 66);
}
