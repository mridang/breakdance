//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_new_protocol_requirement_is_a_breaking_finding() {
    let old = base();
    let mut new = base();
    let mut req = sym(&mut new, "DemoLib.Transport.send(_:)").clone();
    req.id = "DemoLib.Transport.fetch()".into();
    req.name = "fetch()".into();
    new.symbols.push(req);
    let findings = run("PROTOCOL_REQUIREMENT_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Breaking);
    assert_eq!(findings[0].symbol, "DemoLib.Transport.fetch()");
}
