//! The type rules: the written type of a property or alias, and the return type of a callable.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

const INTERNALS_ID: &str = "DemoLib._Internals.id";
const FETCH: &str = "DemoLib.Client.fetch()";

#[test]
fn a_changed_property_type_gives_one_finding_with_both_types() {
    let mut new = base();
    sym(&mut new, INTERNALS_ID).ty = Some(ty("String"));
    let finding = only(run("MEMBER_TYPE_CHANGED", &base(), &new));
    assert_eq!(finding.facts.code, Code::TypeChanged);
    assert_eq!(finding.facts.kind, "property");
    assert_eq!(finding.facts.name, "id");
    assert_eq!(finding.facts.owner.as_deref(), Some("DemoLib._Internals"));
    assert_eq!(finding.facts.before.as_deref(), Some("Int"));
    assert_eq!(finding.facts.after.as_deref(), Some("String"));
}

#[test]
fn a_changed_return_type_gives_one_finding_with_both_types() {
    let mut new = base();
    sym(&mut new, FETCH).signature.as_mut().unwrap().returns = Some(ty("Headers"));
    let finding = only(run("RETURN_TYPE_CHANGED", &base(), &new));
    assert_eq!(finding.facts.code, Code::ReturnTypeChanged);
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "fetch");
    assert_eq!(finding.facts.before.as_deref(), Some("Response"));
    assert_eq!(finding.facts.after.as_deref(), Some("Headers"));
}
