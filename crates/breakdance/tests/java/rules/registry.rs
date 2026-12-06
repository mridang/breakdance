//! The Java rule registry: every rule id appears once.

use breakdance::languages::java::rules::rules;

#[test]
fn the_java_registry_has_each_rule_id_once() {
    let mut ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}
