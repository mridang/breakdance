//! The discardable-result rule: a public function loses `@discardableResult`.

use super::snapshots::*;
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
        "public Method DemoLib.Client.fetch() lost @discardableResult"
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
