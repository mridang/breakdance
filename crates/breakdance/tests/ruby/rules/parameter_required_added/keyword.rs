//! The keyword cases of the required-parameter rule: an optional keyword that becomes required.

use crate::rules::fixtures::*;

#[test]
fn an_optional_keyword_made_required_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::KeywordOnly, true)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::KeywordOnly, false)],
    )]);
    let found = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.code, Code::ParameterAdded);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("retries"));
}
