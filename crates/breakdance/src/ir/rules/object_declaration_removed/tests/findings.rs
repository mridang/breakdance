use super::*;

#[test]
fn identical_go_snapshots_give_no_findings() {
    let snap = snapshot(GO);
    assert!(run(&snap, &snap).is_empty());
}

#[test]
fn identical_python_snapshots_give_no_findings() {
    let snap = snapshot(PYTHON);
    assert!(run(&snap, &snap).is_empty());
}

#[test]
fn removing_a_public_go_function_gives_one_finding() {
    let old = snapshot(GO);
    let new = without(&old, "example.com/lib.NewClient");
    let findings = run(&old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "OBJECT_DECLARATION_REMOVED");
    assert_eq!(findings[0].severity, Severity::Breaking);
    assert_eq!(findings[0].symbol, "example.com/lib.NewClient");
    assert_eq!(
        findings[0].message,
        "The function NewClient was removed. Code that uses it fails."
    );
}

#[test]
fn removing_a_public_python_method_gives_one_finding() {
    let old = snapshot(PYTHON);
    let new = without(&old, "demo_lib.client.Client.fetch");
    let findings = run(&old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "demo_lib.client.Client.fetch");
}

#[test]
fn removing_a_private_symbol_gives_no_finding() {
    let old = snapshot(GO);
    let private = old
        .symbols
        .iter()
        .find(|s| s.visibility == crate::model::Visibility::Private)
        .or_else(|| {
            old.symbols
                .iter()
                .find(|s| s.visibility == crate::model::Visibility::Internal)
        })
        .unwrap()
        .id
        .clone();
    let new = without(&old, &private);
    assert!(run(&old, &new).is_empty());
}
