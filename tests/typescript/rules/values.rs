//! TypeScript rule tests: values.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::values::*;
use super_ast::model::*;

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
    assert_eq!(findings[0].message, "LIMIT value changed: 10 -> 20");
}
