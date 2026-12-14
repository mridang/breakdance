//! The passing rules: a parameter changes how it is passed, by value kind or by reference.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::ParamKind;

const INIT: &str = "DemoLib.Client.init(transport:)";

#[test]
fn a_parameter_whose_kind_changes_gives_one_finding_with_both_kinds() {
    let old = base();
    let mut new = base();
    sym(&mut new, INIT).signature.as_mut().unwrap().params[0].kind = ParamKind::PositionalOnly;
    let finding = only(run("PARAMETER_KIND_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::ParameterPassingChanged);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("keyword_only"));
    assert_eq!(finding.facts.after.as_deref(), Some("positional_only"));
}

#[test]
fn a_parameter_that_becomes_inout_gives_one_finding_with_both_passings() {
    let old = base();
    let mut new = base();
    sym(&mut new, INIT).signature.as_mut().unwrap().params[0].kind = ParamKind::ByRef;
    let finding = only(run("PARAMETER_REFERENCE_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::ParameterPassingChanged);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("value"));
    assert_eq!(finding.facts.after.as_deref(), Some("inout"));
}
