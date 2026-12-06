use super::*;

#[test]
fn exit_code_is_0_when_there_is_nothing_to_report() {
    let empty = scratch(
        "empty.json",
        r#"{"schema_version":1,"language":"java","package":"p",
"source":{"tool":"t","tool_version":null,"format_version":null},"symbols":[],"unresolved":[]}"#,
    );
    let o = run(&["check", &empty]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert!(stdout(&o).contains("no findings"));
}

#[test]
fn text_output_has_one_block_per_finding_with_path_and_hint() {
    let o = run(&["check", &leakdemo("java")]);
    let t = stdout(&o);
    assert!(t.contains("2 finding(s)"), "{t}");
    assert!(t.contains("dependency_leak"));
    assert!(t.contains("public symbol: demo.lib.Client#headers()"));
    assert!(t.contains("exposed type:  dep.Headers"));
    assert!(t.contains("origin:        external"));
    assert!(t.contains("path:          demo.lib.Client#headers() -> dep.Headers"));
    assert!(t.contains("allow it with: allow_external = [\"dep.*\"]"));
    assert!(t.contains("internal_leak"));
    assert!(t.contains("demo.lib.Client#peek() -> demo.lib.Internals"));
}

#[test]
fn json_output_has_the_documented_fields() {
    let o = run(&["check", &leakdemo("java"), "--format", "json"]);
    let f = findings(&o);
    assert_eq!(f.len(), 2);
    assert_eq!(f[0]["rule"], "dependency_leak");
    assert_eq!(f[0]["symbol"], "demo.lib.Client#headers()");
    assert_eq!(f[0]["exposed"], "dep.Headers");
    assert_eq!(f[0]["origin"], "external");
    assert_eq!(f[0]["path"][1], "dep.Headers");
    assert_eq!(f[0]["hint"], "allow_external = [\"dep.*\"]");
    assert!(f[1]["hint"].is_null());
    assert!(
        f[0]["snapshot"]
            .as_str()
            .unwrap()
            .ends_with("leakdemo-java.json")
    );
}

#[test]
fn several_snapshots_are_checked_separately() {
    let (a, b) = (leakdemo("java"), leakdemo("go"));
    let t = stdout(&run(&["check", &a, &b]));
    assert!(t.contains("leakdemo-java.json: 2 finding(s)"), "{t}");
    assert!(t.contains("leakdemo-go.json: 3 finding(s)"), "{t}");
}
