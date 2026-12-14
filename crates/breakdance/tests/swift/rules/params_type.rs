//! The parameter type rule: a parameter of a public callable changes its written type.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

const INIT: &str = "DemoLib.Client.init(transport:)";

#[test]
fn a_changed_parameter_type_gives_one_finding_with_both_types() {
    let old = base();
    let mut new = base();
    sym(&mut new, INIT).signature.as_mut().unwrap().params[0].ty = Some(ty("String"));
    let finding = only(run("PARAMETER_TYPE_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::ParameterTypeChanged);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.name, "init");
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("any Transport"));
    assert_eq!(finding.facts.after.as_deref(), Some("String"));
}
