//! TypeScript rule tests: values.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::*;

#[test]
fn constant_value_changed_reports_the_old_and_new_value() {
    let mut before = member(None, "LIMIT", Kind::Constant);
    before.value = Some("10".into());
    let mut after = member(None, "LIMIT", Kind::Constant);
    after.value = Some("20".into());
    let findings = run(
        &ConstantValueChanged,
        &snapshot(vec![before]),
        &snapshot(vec![after]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The value of the constant LIMIT changed from 10 to 20. Programs behave differently."
    );
    assert_eq!(findings[0].facts.code, Code::ValueChanged);
    assert_eq!(findings[0].facts.name, "LIMIT");
    assert_eq!(findings[0].facts.before.as_deref(), Some("10"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("20"));
}

#[test]
fn constant_value_changed_names_a_value_typedoc_does_not_print() {
    let mut before = member(None, "FetchImpl", Kind::Constant);
    before.value = Some("...".into());
    let mut after = member(None, "FetchImpl", Kind::Constant);
    after.value = Some("'FetchImpl'".into());
    let findings = run(
        &ConstantValueChanged,
        &snapshot(vec![before]),
        &snapshot(vec![after]),
    );
    assert_eq!(
        findings[0].message,
        "The value of the constant FetchImpl changed from a computed value to 'FetchImpl'. Programs behave differently."
    );
}
