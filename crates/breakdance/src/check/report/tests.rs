use super::*;
use crate::ir::taxonomy::{Code, Facts};

fn sample() -> Finding {
    Finding {
        rule: RULE_DEPENDENCY.into(),
        symbol: "a.B#c()".into(),
        exposed: "dep.Headers".into(),
        origin: "external".into(),
        path: vec!["a.B#c()".into(), "dep.Headers".into()],
        hint: Some("allow_external = [\"dep.*\"]".into()),
        file: None,
        line: None,
        facts: Facts::new(Code::DependencyExposed, "method", "c"),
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
    assert!(o.get("file").is_none() && o.get("line").is_none());
}

#[test]
fn json_carries_the_file_and_line_of_a_located_finding() {
    let located = Finding {
        file: Some("a/b.go".into()),
        line: Some(4),
        ..sample()
    };
    let v: serde_json::Value =
        serde_json::from_str(&json(&[("s.json".into(), vec![located])])).unwrap();
    assert_eq!(v[0]["file"], "a/b.go");
    assert_eq!(v[0]["line"], 4);
}

#[test]
fn text_names_the_declaration_only_when_the_finding_has_a_file() {
    let located = Finding {
        file: Some("a/b.go".into()),
        line: Some(4),
        ..sample()
    };
    let file_only = Finding {
        file: Some("a/b.go".into()),
        ..sample()
    };
    assert!(text("s.json", &[located]).contains("  declared at:   a/b.go:4\n"));
    assert!(text("s.json", &[file_only]).contains("  declared at:   a/b.go\n"));
    assert!(!text("s.json", &[sample()]).contains("declared at"));
}

/// One symbol: its id, its parent and its file and line.
type Entry<'a> = (&'a str, Option<&'a str>, Option<(&'a str, Option<u32>)>);

/// A snapshot of these `(id, parent, location)` symbols.
fn snapshot(symbols: &[Entry]) -> Snapshot {
    let symbols = symbols
        .iter()
        .map(|(id, parent, location)| Symbol {
            parent: parent.map(String::from),
            location: location.map(|(file, line)| Location {
                linked: false,
                file: file.into(),
                line,
            }),
            ..Symbol::new(*id, crate::model::Kind::Method, *id)
        })
        .collect();
    Snapshot {
        schema_version: 1,
        language: "go".into(),
        package: "p".into(),
        source: crate::model::SourceInfo {
            tool: "t".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

#[test]
fn a_leak_is_placed_at_its_public_symbol() {
    let snap = snapshot(&[("a.B#c()", None, Some(("b.go", Some(7))))]);
    let finding = sample().located_by(&Locator::new(&snap));
    assert_eq!(
        (finding.file.as_deref(), finding.line),
        (Some("b.go"), Some(7))
    );
}

#[test]
fn a_leak_whose_symbol_has_no_location_is_placed_at_its_nearest_located_ancestor() {
    let snap = snapshot(&[
        ("a", None, Some(("a/doc.go", None))),
        ("a.B", Some("a"), None),
        ("a.B#c()", Some("a.B"), None),
    ]);
    let finding = sample().located_by(&Locator::new(&snap));
    assert_eq!(
        (finding.file.as_deref(), finding.line),
        (Some("a/doc.go"), None)
    );
}

#[test]
fn a_leak_located_nowhere_has_no_file_or_line() {
    let snap = snapshot(&[
        ("a.B", Some("a.B#c()"), None),
        ("a.B#c()", Some("a.B"), None),
    ]);
    let finding = sample().located_by(&Locator::new(&snap));
    assert_eq!((finding.file, finding.line), (None, None));
}

#[test]
fn json_carries_the_change_fields_and_no_severity() {
    let v: serde_json::Value =
        serde_json::from_str(&json(&[("s.json".into(), vec![sample()])])).unwrap();

    assert_eq!(v[0]["change"], "dependency.exposed");
    assert_eq!(v[0]["name"], "c");
    assert!(v[0].get("severity").is_none());
}
