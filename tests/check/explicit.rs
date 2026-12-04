use super::*;

const EXPLICIT: &str = r#"{
  "schema_version": 1, "language": "php", "package": "p",
  "source": {"tool": "t", "tool_version": null, "format_version": null},
  "unresolved": [],
  "symbols": [
    {"id": "A", "kind": "class", "name": "A", "parent": null, "visibility": "public", "modifiers":
    [],
     "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null,
     "deprecated": null,
     "internal": false, "docs": "A client.\n@api", "annotations": [], "ext": {}},
    {"id": "A::get()", "kind": "method", "name": "get", "parent": "A", "visibility": "public",
    "modifiers": [],
     "type_params": [], "supertypes": [], "ty": null, "value": null, "deprecated": null,
     "signature": {"params": [], "returns": {"text": "B", "origin": "internal", "target": "B",
     "args": [], "nullable": null}, "throws": []},
     "internal": false, "docs": null, "annotations": [], "ext": {}},
    {"id": "B", "kind": "class", "name": "B", "parent": null, "visibility": "public", "modifiers":
    [],
     "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null,
     "deprecated": null,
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
