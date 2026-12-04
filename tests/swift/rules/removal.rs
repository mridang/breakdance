//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::languages::swift::rules::rules;
use super_ast::model::Visibility as Vis;

#[test]
fn identical_swift_snapshots_give_no_findings() {
    let snap = base();
    for rule in rules() {
        assert!(run(rule.id(), &snap, &snap).is_empty(), "{}", rule.id());
    }
}

#[test]
fn removing_a_public_method_gives_one_removal() {
    let old = base();
    let mut new = old.clone();
    new.symbols.retain(|s| s.id != "DemoLib.Client.fetch()");
    let findings = run("OBJECT_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "OBJECT_REMOVED");
    assert_eq!(findings[0].symbol, "DemoLib.Client.fetch()");
    assert_eq!(
        findings[0].message,
        "public Method DemoLib.Client.fetch() was removed"
    );
}

#[test]
fn narrowing_access_counts_as_a_removal() {
    let old = base();
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Client.headers()").visibility = Vis::Internal;
    let findings = run("OBJECT_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "DemoLib.Client.headers()");
}

#[test]
fn a_public_member_of_an_internal_type_is_not_api() {
    let mut old = base();
    sym(&mut old, "DemoLib.Cache.init()").visibility = Vis::Public;
    let mut new = old.clone();
    new.symbols.retain(|s| s.id != "DemoLib.Cache.init()");
    assert!(run("OBJECT_REMOVED", &old, &new).is_empty());
}
