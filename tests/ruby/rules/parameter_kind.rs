//! The Ruby parameter kind rule tests: a parameter whose kind changes.

use super::fixtures::*;

#[test]
fn a_positional_parameter_becoming_a_keyword_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::Positional, false)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::KeywordOnly, false)],
    )]);
    assert_eq!(run("PARAMETER_CHANGED_KIND", &old, &new).len(), 1);
}
