//! Explicit public-API markers and internal markers, on a PHP snapshot.

use super::*;

const EXPLICIT: &str = r#"{
      "schema_version": 1, "language": "php", "package": "p",
      "source": {"tool": "t", "tool_version": null, "format_version": null},
      "unresolved": [],
      "symbols": [
        {"id": "A", "kind": "class", "name": "A", "parent": null, "visibility": "public",
        "modifiers": [],
         "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null,
         "deprecated": null,
         "internal": false, "docs": "A client.\n@api", "annotations": [], "ext": {}},
        {"id": "A::get()", "kind": "method", "name": "get", "parent": "A", "visibility": "public",
        "modifiers": [],
         "type_params": [], "supertypes": [], "ty": null, "value": null, "deprecated": null,
         "signature": {"params": [], "returns": {"text": "B", "origin": "internal", "target": "B",
         "args": [], "nullable": null}, "throws": []},
         "internal": false, "docs": null, "annotations": [], "ext": {}},
        {"id": "B", "kind": "class", "name": "B", "parent": null, "visibility": "public",
        "modifiers": [],
         "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null,
         "deprecated": null,
         "internal": false, "docs": null, "annotations": [], "ext": {}}
      ]
    }"#;

#[test]
fn default_mode_treats_public_unmarked_classes_as_public_api() {
    assert!(run(EXPLICIT, "", false).is_empty());
}

#[test]
fn explicit_mode_reports_a_public_but_unmarked_class_as_internal_api() {
    let f = run(EXPLICIT, "[policy]\npublic_api_markers = [\"@api\"]", false);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].rule, RULE_INTERNAL);
    assert_eq!(f[0].symbol, "A::get()");
    assert_eq!(f[0].path, ["A::get()", "B"]);
}

#[test]
fn marking_the_class_too_makes_explicit_mode_clean() {
    let json = EXPLICIT.replace(
        "\"internal\": false, \"docs\": null, \"annotations\": [], \"ext\": {}}\n      ]",
        "\"internal\": false, \"docs\": \"@api\", \"annotations\": [], \"ext\": {}}\n      ]",
    );
    assert!(run(&json, "[policy]\npublic_api_markers = [\"@api\"]", false).is_empty());
}

#[test]
fn internal_markers_from_the_policy_hide_a_symbol() {
    let json = EXPLICIT.replace(
        "\"docs\": null, \"annotations\": [], \"ext\": {}}\n      ]",
        "\"docs\": \"@private\", \"annotations\": [], \"ext\": {}}\n      ]",
    );
    let f = run(&json, "[policy]\ninternal_markers = [\"@private\"]", false);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].exposed, "B");
}
