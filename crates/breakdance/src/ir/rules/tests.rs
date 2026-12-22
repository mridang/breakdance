use super::*;
use crate::adapters::LANGUAGES;

#[test]
fn every_adapter_language_has_a_registry_entry() {
    for language in LANGUAGES {
        assert!(for_language(language).is_some(), "{language} has no rules");
    }
    assert_eq!(languages().count(), LANGUAGES.len());
}

#[test]
fn an_unknown_language_has_no_rules() {
    assert!(for_language("cobol").is_none());
}

#[test]
fn every_language_has_unique_rule_ids_and_the_shared_removal_rule_unless_it_opts_out() {
    for language in LANGUAGES {
        let rules = for_language(language).unwrap();
        let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{language}: {ids:?}");
        let removals = ids
            .iter()
            .filter(|id| **id == "OBJECT_DECLARATION_REMOVED")
            .count();
        assert_eq!(removals, usize::from(*language != "java"), "{language}");
    }
}

#[test]
fn go_runs_its_own_seventeen_rules_with_unique_ids() {
    let rules = for_language("go").unwrap();
    let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
    assert_eq!(ids.len(), 17);
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "{ids:?}");
}

#[test]
fn php_runs_the_shared_rule_and_its_kinds() {
    let ids: Vec<&str> = for_language("php")
        .unwrap()
        .iter()
        .map(|r| r.id())
        .collect();
    assert_eq!(ids.len(), 40);
    assert_eq!(ids[0], "OBJECT_DECLARATION_REMOVED");
    assert_eq!(ids[1], "TYPE_SUPERTYPE_REMOVED");
}

#[test]
fn rust_runs_the_shared_rule_and_its_kinds() {
    let ids: Vec<&str> = for_language("rust")
        .unwrap()
        .iter()
        .map(|r| r.id())
        .collect();
    assert_eq!(ids.len(), 55);
    assert_eq!(ids[0], "OBJECT_DECLARATION_REMOVED");
    assert_eq!(ids[1], "TRAIT_SUPERTRAIT_ADDED");
}

#[test]
fn dart_runs_its_own_rules_with_unique_ids() {
    let rules = for_language("dart").unwrap();
    let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
    let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len());
    assert!(ids.contains(&"OBJECT_DECLARATION_REMOVED"));
}

#[test]
fn every_rule_declares_at_least_one_change_code() {
    for language in LANGUAGES {
        for rule in for_language(language).unwrap() {
            assert!(!rule.codes().is_empty(), "{language} {}", rule.id());
        }
    }
    assert!(!core::unexplained::SPEC.codes.is_empty());
}

#[test]
fn a_rule_has_one_severity_in_every_language() {
    let mut seen = std::collections::BTreeMap::new();
    for language in LANGUAGES {
        for rule in for_language(language).unwrap() {
            let first = *seen
                .entry(rule.id())
                .or_insert((*language, rule.severity()));
            assert_eq!(
                rule.severity(),
                first.1,
                "{} differs between {} and {language}",
                rule.id(),
                first.0
            );
        }
    }
}

fn finding(symbol: &str, file: Option<&str>, line: Option<i64>) -> super::super::rule::Finding {
    use super::super::rule::{Finding, Origin, Severity};
    use super::super::taxonomy::{Code, Facts};
    Finding {
        rule: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        symbol: symbol.to_string(),
        file: file.map(String::from),
        line,
        side: file.map(|_| Origin::Head),
        precision: None,
        message: "The property p was removed.".into(),
        facts: Facts::new(Code::DeclarationRemoved, "property", "p"),
    }
}

#[test]
fn a_typescript_symbol_found_under_two_paths_at_one_place_is_reported_once() {
    let findings = vec![
        finding("pkg.report.Summary.p", Some("src/report.ts"), Some(34)),
        finding("Summary.p", Some("src/report.ts"), Some(34)),
        finding("Other.p", Some("src/report.ts"), Some(40)),
    ];
    let kept = distinct("typescript", findings);
    let symbols: Vec<&str> = kept.iter().map(|f| f.symbol.as_str()).collect();
    assert_eq!(symbols, ["pkg.report.Summary.p", "Other.p"]);
}

#[test]
fn a_rust_item_found_under_two_paths_at_one_place_is_reported_once() {
    let findings = vec![
        finding(
            "service::systemd::f",
            Some("crates/service/src/systemd.rs"),
            Some(58),
        ),
        finding(
            "tornas::systemd::f",
            Some("crates/service/src/systemd.rs"),
            Some(58),
        ),
    ];
    assert_eq!(distinct("rust", findings).len(), 1);
}

#[test]
fn a_typescript_member_requirement_found_under_two_owner_paths_is_reported_once() {
    use super::super::taxonomy::{Code, Facts};
    let required = |owner: &str| {
        let mut f = finding(&format!("{owner}.p"), Some("src/report.ts"), Some(124));
        f.message =
            format!("{owner} now requires the property p. Every implementation must add it.");
        f.facts = Facts::new(Code::MemberRequirementAdded, "property", "p");
        f.facts.owner = Some(owner.to_string());
        f
    };
    let findings = vec![
        required("@scope/pkg.report.Saved"),
        required("Saved"),
        required("Other"),
    ];
    let kept = distinct("typescript", findings);
    let symbols: Vec<&str> = kept.iter().map(|f| f.symbol.as_str()).collect();
    assert_eq!(symbols, ["@scope/pkg.report.Saved.p", "Other.p"]);
}

#[test]
fn findings_without_a_file_are_never_merged() {
    let findings = vec![finding("a.p", None, None), finding("b.p", None, None)];
    assert_eq!(distinct("typescript", findings).len(), 2);
}

#[test]
fn another_language_keeps_every_finding() {
    let findings = vec![
        finding("a.p", Some("A.java"), Some(3)),
        finding("b.p", Some("A.java"), Some(3)),
    ];
    assert_eq!(distinct("java", findings).len(), 2);
}
