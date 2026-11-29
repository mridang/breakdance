//! The `check` and `import` commands, run through the built binary.

use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn leakdemo(lang: &str) -> String {
    root()
        .join(format!(
            "tests/fixtures/{lang}/snapshots/leakdemo-{lang}.json"
        ))
        .to_string_lossy()
        .into_owned()
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_super-ast"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn scratch(name: &str, content: &str) -> String {
    let dir = std::env::temp_dir().join(format!("super-ast-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path.to_string_lossy().into_owned()
}

const LANGS: [&str; 10] = [
    "java",
    "dotnet",
    "php",
    "python",
    "ruby",
    "typescript",
    "go",
    "rust",
    "swift",
    "dart",
];

fn findings(o: &Output) -> Vec<serde_json::Value> {
    serde_json::from_str(&stdout(o)).unwrap()
}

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
fn exit_code_is_0_when_there_is_nothing_to_report() {
    let empty = scratch(
        "empty.json",
        r#"{"schema_version":1,"language":"java","package":"p","source":{"tool":"t","tool_version":null,"format_version":null},"symbols":[],"unresolved":[]}"#,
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

#[test]
fn policy_parse_errors_exit_2_and_name_the_problem() {
    let bad_key = scratch("badkey.toml", "[policy]\nallow_extern = []\n");
    let o = run(&["check", &leakdemo("java"), "--policy", &bad_key]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("allow_extern"), "{}", stderr(&o));
    let bad_toml = scratch("badtoml.toml", "[policy\n");
    assert_eq!(
        run(&["check", &leakdemo("java"), "--policy", &bad_toml])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn usage_and_io_errors_exit_2() {
    assert_eq!(run(&[]).status.code(), Some(2));
    assert_eq!(run(&["check"]).status.code(), Some(2));
    assert_eq!(
        run(&["check", "/nonexistent/snapshot.json"]).status.code(),
        Some(2)
    );
    assert_eq!(
        run(&["check", &leakdemo("java"), "--format", "xml"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        run(&["check", &leakdemo("java"), "--policy", "/nonexistent.toml"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        run(&["check", &leakdemo("java"), "--bogus"]).status.code(),
        Some(2)
    );
    let garbage = scratch("garbage.json", "{}");
    assert_eq!(run(&["check", &garbage]).status.code(), Some(2));
}

const EXPLICIT: &str = r#"{
  "schema_version": 1, "language": "php", "package": "p",
  "source": {"tool": "t", "tool_version": null, "format_version": null},
  "unresolved": [],
  "symbols": [
    {"id": "A", "kind": "class", "name": "A", "parent": null, "visibility": "public", "modifiers": [],
     "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null, "deprecated": null,
     "internal": false, "docs": "A client.\n@api", "annotations": [], "ext": {}},
    {"id": "A::get()", "kind": "method", "name": "get", "parent": "A", "visibility": "public", "modifiers": [],
     "type_params": [], "supertypes": [], "ty": null, "value": null, "deprecated": null,
     "signature": {"params": [], "returns": {"text": "B", "origin": "internal", "target": "B", "args": [], "nullable": null}, "throws": []},
     "internal": false, "docs": null, "annotations": [], "ext": {}},
    {"id": "B", "kind": "class", "name": "B", "parent": null, "visibility": "public", "modifiers": [],
     "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null, "deprecated": null,
     "internal": false, "docs": null, "annotations": [], "ext": {}}
  ]
}"#;

#[test]
fn explicit_marker_mode_reports_a_public_but_unmarked_class() {
    let snap = scratch("explicit.json", EXPLICIT);
    assert_eq!(run(&["check", &snap]).status.code(), Some(0));
    let policy = scratch(
        "explicit.toml",
        "[policy]\npublic_api_markers = [\"@api\"]\n",
    );
    let o = run(&["check", &snap, "--policy", &policy, "--format", "json"]);
    assert_eq!(o.status.code(), Some(1), "{}", stderr(&o));
    let f = findings(&o);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0]["rule"], "internal_leak");
    assert_eq!(f[0]["symbol"], "A::get()");
    assert_eq!(f[0]["exposed"], "B");
}

fn sample(rel: &str) -> String {
    let (lang, file) = rel.split_once('/').unwrap();
    root()
        .join("tests")
        .join("fixtures")
        .join(lang)
        .join("samples")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

#[test]
fn import_writes_a_snapshot_that_check_can_read() {
    let out = scratch("imported.json", "");
    let o = run(&["import", "java", &sample("java/leakdemo.json"), "-o", &out]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let o = run(&["check", &out, "--format", "json"]);
    assert_eq!(o.status.code(), Some(1), "{}", stderr(&o));
    assert_eq!(findings(&o).len(), 2);
}

#[test]
fn import_swift_merges_several_inputs() {
    let out = scratch("swift.json", "");
    let o = run(&[
        "import",
        "swift",
        &sample("swift/TestcontainersCore.symbols.trimmed.json"),
        &sample("swift/TestcontainersCompose.symbols.json"),
        "-o",
        &out,
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert!(
        std::fs::read_to_string(&out)
            .unwrap()
            .contains("\"language\": \"swift\"")
    );
}

#[test]
fn import_rejects_several_inputs_for_other_languages_and_missing_inputs() {
    assert_eq!(
        run(&["import", "java", "a.json", "b.json"]).status.code(),
        Some(2)
    );
    assert_eq!(run(&["import", "java"]).status.code(), Some(2));
    assert_eq!(
        run(&["import", "cobol", &sample("java/leakdemo.json")])
            .status
            .code(),
        Some(2)
    );
}
