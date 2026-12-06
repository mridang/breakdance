//! The leakdemo fixtures: both leak rules, the allow list, attribution and hints.

use super::*;

#[test]
fn every_leakdemo_reports_the_internal_and_the_dependency_leak() {
    for (lang, json) in LANGS {
        let f = run(json, "", false);
        let internal: Vec<_> = f.iter().filter(|f| f.rule == RULE_INTERNAL).collect();
        let dep: Vec<_> = f.iter().filter(|f| f.rule == RULE_DEPENDENCY).collect();
        assert!(!internal.is_empty(), "{lang}: no internal leak in {f:#?}");
        assert!(!dep.is_empty(), "{lang}: no dependency leak in {f:#?}");
        assert!(
            dep.iter()
                .all(|d| d.exposed.to_lowercase().contains("headers")),
            "{lang}: unexpected dependency leak {dep:#?}"
        );
        assert!(
            f.iter().all(|f| f.path.len() >= 2 && f.path[0] == f.symbol),
            "{lang}: {f:#?}"
        );
    }
}

#[test]
fn allow_external_suppresses_only_the_dependency_leak() {
    for (lang, json) in LANGS {
        let all = run(json, "", false);
        let allowed = run(json, "[policy]\nallow_external = [\"*Headers\"]", false);
        assert!(
            allowed.iter().all(|f| f.rule == RULE_INTERNAL),
            "{lang}: {allowed:#?}"
        );
        let internal = all.iter().filter(|f| f.rule == RULE_INTERNAL).count();
        assert_eq!(allowed.len(), internal, "{lang}");
    }
}

#[test]
fn java_findings_are_attributed_to_the_member_not_the_class() {
    let f = run(LANGS[0].1, "", false);
    let symbols: Vec<_> = f
        .iter()
        .map(|f| (f.rule.as_str(), f.symbol.as_str()))
        .collect();
    assert_eq!(
        symbols,
        [
            (RULE_DEPENDENCY, "demo.lib.Client#headers()"),
            (RULE_INTERNAL, "demo.lib.Client#peek()"),
        ]
    );
    assert_eq!(f[1].path, ["demo.lib.Client#peek()", "demo.lib.Internals"]);
}

#[test]
fn all_reaching_adds_the_enclosing_symbols() {
    let narrow = run(LANGS[0].1, "", false);
    let raw = run(LANGS[0].1, "", true);
    assert!(raw.len() > narrow.len());
    assert!(
        raw.iter()
            .any(|f| f.symbol == "demo.lib.Client" && f.rule == RULE_INTERNAL)
    );
    let client = raw
        .iter()
        .find(|f| f.symbol == "demo.lib.Client" && f.rule == RULE_INTERNAL)
        .unwrap();
    assert_eq!(
        client.path,
        [
            "demo.lib.Client",
            "demo.lib.Client#peek()",
            "demo.lib.Internals"
        ]
    );
}

#[test]
fn dependency_hint_names_the_glob_to_add() {
    let f = run(LANGS[0].1, "", false);
    assert_eq!(f[0].hint.as_deref(), Some("allow_external = [\"dep.*\"]"));
    assert!(f[1].hint.is_none());
}
