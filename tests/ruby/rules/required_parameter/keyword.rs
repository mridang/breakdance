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
    assert_eq!(run("REQUIRED_PARAMETER_ADDED", &old, &new).len(), 1);
}
