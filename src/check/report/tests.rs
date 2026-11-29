use super::*;

fn sample() -> Finding {
    Finding {
        rule: RULE_DEPENDENCY.into(),
        symbol: "a.B#c()".into(),
        exposed: "dep.Headers".into(),
        origin: "external".into(),
        path: vec!["a.B#c()".into(), "dep.Headers".into()],
        hint: Some("allow_external = [\"dep.*\"]".into()),
    }
}

#[test]
fn text_lists_every_field_and_the_hint() {
    let t = text("s.json", &[sample()]);
    for needle in [
        "s.json: 1 finding(s)",
        "dependency_leak",
        "public symbol: a.B#c()",
        "exposed type:  dep.Headers",
        "origin:        external",
        "a.B#c() -> dep.Headers",
        "allow it with: allow_external = [\"dep.*\"]",
    ] {
        assert!(t.contains(needle), "{needle} missing in {t}");
    }
}

#[test]
fn text_without_findings_says_so() {
    assert_eq!(text("s.json", &[]), "s.json: no findings\n");
}

#[test]
fn json_is_an_array_with_the_snapshot_and_all_fields() {
    let v: serde_json::Value =
        serde_json::from_str(&json(&[("s.json".into(), vec![sample()])])).unwrap();
    let o = &v[0];
    assert_eq!(o["snapshot"], "s.json");
    assert_eq!(o["rule"], "dependency_leak");
    assert_eq!(o["path"][1], "dep.Headers");
    assert_eq!(o["hint"], "allow_external = [\"dep.*\"]");
}
