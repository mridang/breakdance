//! The discardable-result rule: a public function loses `@discardableResult`.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use serde_json::json;

const FETCH: &str = "DemoLib.Client.fetch()";

fn discardable(mut snap: breakdance::model::Snapshot) -> breakdance::model::Snapshot {
    sym(&mut snap, FETCH)
        .ext
        .insert("discardable_result".into(), json!(true));
    snap
}

#[test]
fn a_public_function_that_loses_discardable_result_gives_one_finding() {
    let old = discardable(base());
    let new = base();
    let findings = run("DISCARDABLE_RESULT_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The method fetch must now have its result used. Callers that ignore it get a warning."
    );
}

#[test]
fn a_function_that_gains_or_keeps_discardable_result_gives_no_finding() {
    assert!(run("DISCARDABLE_RESULT_REMOVED", &base(), &discardable(base())).is_empty());
    assert!(
        run(
            "DISCARDABLE_RESULT_REMOVED",
            &discardable(base()),
            &discardable(base())
        )
        .is_empty()
    );
}

#[test]
fn a_lost_discardable_result_gives_the_must_use_modifier() {
    let finding = only(run(
        "DISCARDABLE_RESULT_REMOVED",
        &discardable(base()),
        &base(),
    ));
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("must-use"));
    assert_eq!(finding.facts.impact.as_str(), "callers");
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "fetch");
}

#[test]
fn a_function_that_now_returns_nothing_gives_no_finding() {
    let mut new = base();
    sym(&mut new, FETCH).signature.as_mut().unwrap().returns = None;
    assert!(run("DISCARDABLE_RESULT_REMOVED", &discardable(base()), &new).is_empty());
}

#[test]
fn a_function_that_now_returns_void_gives_no_finding() {
    let mut new = base();
    sym(&mut new, FETCH).signature.as_mut().unwrap().returns = Some(ty("Void"));
    assert!(run("DISCARDABLE_RESULT_REMOVED", &discardable(base()), &new).is_empty());
}
