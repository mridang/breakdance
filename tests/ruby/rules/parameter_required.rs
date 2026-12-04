//! The Ruby required rule tests: an optional parameter that becomes required.

use super::fixtures::*;

#[test]
fn an_optional_parameter_becoming_required_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::Positional, true)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::Positional, false)],
    )]);
    let found = run("PARAMETER_REQUIRED_CHANGED", &old, &new);
    assert_eq!(
        messages(&found),
        ["public Method Client#run parameter retries became required"]
    );
}
