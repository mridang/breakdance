//! The default rule: a parameter's written default value changes.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

const STATUS_INIT: &str = "DemoLib.Response.init(status:)";

#[test]
fn a_changed_default_gives_one_finding_with_the_parameter_and_both_values() {
    let mut old = base();
    sym(&mut old, STATUS_INIT)
        .signature
        .as_mut()
        .unwrap()
        .params[0]
        .default = Some("0".into());
    let mut new = base();
    sym(&mut new, STATUS_INIT)
        .signature
        .as_mut()
        .unwrap()
        .params[0]
        .default = Some("1".into());
    let finding = only(run("PARAMETER_DEFAULT_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::DefaultChanged);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.name, "init");
    assert_eq!(finding.facts.parameter.as_deref(), Some("status"));
    assert_eq!(finding.facts.before.as_deref(), Some("0"));
    assert_eq!(finding.facts.after.as_deref(), Some("1"));
}
