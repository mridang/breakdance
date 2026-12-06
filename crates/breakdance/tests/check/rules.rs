use super::*;

#[test]
fn every_leakdemo_exits_1_with_both_rules_reported() {
    for lang in LANGS {
        let o = run(&["check", &leakdemo(lang), "--format", "json"]);
        assert_eq!(o.status.code(), Some(1), "{lang}: {}", stderr(&o));
        let rules: Vec<_> = findings(&o)
            .iter()
            .map(|f| f["rule"].as_str().unwrap().to_string())
            .collect();
        assert!(
            rules.contains(&"internal_leak".to_string()),
            "{lang}: {rules:?}"
        );
        assert!(
            rules.contains(&"dependency_leak".to_string()),
            "{lang}: {rules:?}"
        );
    }
}

#[test]
fn allow_external_leaves_only_the_internal_leak_for_every_language() {
    let policy = scratch("allow.toml", "[policy]\nallow_external = [\"*Headers\"]\n");
    for lang in LANGS {
        let o = run(&[
            "check",
            &leakdemo(lang),
            "--policy",
            &policy,
            "--format",
            "json",
        ]);
        assert_eq!(o.status.code(), Some(1), "{lang}");
        assert!(
            findings(&o).iter().all(|f| f["rule"] == "internal_leak"),
            "{lang}"
        );
    }
}

#[test]
fn all_reaching_reports_the_enclosing_symbols_too() {
    let narrow = findings(&run(&["check", &leakdemo("java"), "--format", "json"]));
    let raw = findings(&run(&[
        "check",
        &leakdemo("java"),
        "--format",
        "json",
        "--all-reaching",
    ]));
    assert!(raw.len() > narrow.len());
    assert!(raw.iter().any(|f| f["symbol"] == "demo.lib.Client"));
}
