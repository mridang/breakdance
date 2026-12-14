use super::*;
use crate::reporters::tests::{Capture, Fixture};
use serde_json::{Value, json};

#[test]
fn the_default_file_is_breakdance_sarif() {
    assert_eq!(DEFAULT_FILE, "breakdance.sarif");
}

#[test]
fn a_log_has_one_run_with_distinct_rules_and_located_results() {
    let report = Report::ir(vec![
        Fixture::breaking(Some("client.go"), Some(12)),
        Fixture::breaking(Some("client.go"), None),
        Fixture::review(),
    ]);
    let value: Value = serde_json::from_str(&Capture::render(&Sarif, &report)).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let facts = serde_json::Value::Object(Fixture::breaking(None, None).facts.json());
    assert_eq!(
        value,
        json!({
            "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
            "version": "2.1.0",
            "runs": [{
                "tool": {"driver": {
                    "name": "breakdance",
                    "version": version,
                    "rules": [
                        {"id": "OBJECT_DECLARATION_REMOVED"},
                        {"id": "SIGNATURE_CHANGED"},
                    ],
                }},
                "results": [
                    {
                        "ruleId": "OBJECT_DECLARATION_REMOVED",
                        "level": "error",
                        "message": {"text": "public Function p.f was removed"},
                        "properties": facts.clone(),
                        "locations": [{"physicalLocation": {
                            "artifactLocation": {"uri": "client.go"},
                            "region": {"startLine": 12},
                        }}],
                    },
                    {
                        "ruleId": "OBJECT_DECLARATION_REMOVED",
                        "level": "error",
                        "message": {"text": "public Function p.f was removed"},
                        "properties": facts.clone(),
                        "locations": [{"physicalLocation": {
                            "artifactLocation": {"uri": "client.go"},
                        }}],
                    },
                    {
                        "ruleId": "SIGNATURE_CHANGED",
                        "level": "warning",
                        "message": {"text": "public Function p.g changed its parameters"},
                        "properties": facts,
                    },
                ],
            }],
        })
    );
}

#[test]
fn a_leak_without_a_file_has_no_locations_key() {
    let report = Report::check(vec![("a.json".to_string(), vec![Fixture::internal_leak()])]);
    let value: Value = serde_json::from_str(&Capture::render(&Sarif, &report)).unwrap();
    let result = &value["runs"][0]["results"][0];
    assert_eq!(result["ruleId"], "internal_leak");
    assert_eq!(result["level"], "error");
    assert!(result.get("locations").is_none());
}

#[test]
fn an_empty_report_is_a_valid_log_with_no_results() {
    let report = Report::ir(vec![]);
    let value: Value = serde_json::from_str(&Capture::render(&Sarif, &report)).unwrap();
    assert_eq!(value["version"], "2.1.0");
    assert_eq!(value["runs"][0]["results"], json!([]));
    assert_eq!(value["runs"][0]["tool"]["driver"]["rules"], json!([]));
}

#[test]
fn a_located_leak_has_a_physical_location_with_a_region() {
    let report = Report::check(vec![(
        "a.json".to_string(),
        vec![Fixture::located_leak("lib/client.go", Some(4))],
    )]);
    let value: Value = serde_json::from_str(&Capture::render(&Sarif, &report)).unwrap();
    assert_eq!(
        value["runs"][0]["results"][0]["locations"],
        json!([{"physicalLocation": {
            "artifactLocation": {"uri": "lib/client.go"},
            "region": {"startLine": 4},
        }}])
    );
}

#[test]
fn a_file_only_leak_has_a_physical_location_without_a_region() {
    let report = Report::check(vec![(
        "a.json".to_string(),
        vec![Fixture::located_leak("README.md", None)],
    )]);
    let value: Value = serde_json::from_str(&Capture::render(&Sarif, &report)).unwrap();
    assert_eq!(
        value["runs"][0]["results"][0]["locations"],
        json!([{"physicalLocation": {"artifactLocation": {"uri": "README.md"}}}])
    );
}
