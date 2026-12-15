use super::*;
use crate::reporters::tests::{Capture, Fixture};
use serde_json::{Value, json};

#[test]
fn check_prints_the_check_json_array_and_a_newline() {
    let results = vec![("b.json".to_string(), vec![Fixture::internal_leak()])];
    let report = Report::check(results.clone());
    let expected = format!("{}\n", crate::check::report::json(&results));
    assert_eq!(Capture::render(&Json, &report), expected);
}

#[test]
fn ir_check_prints_the_ir_json_array_of_findings() {
    let report = Report::ir(vec![Fixture::breaking(Some("client.go"), Some(12))]);
    let value: Value = serde_json::from_str(&Capture::render(&Json, &report)).unwrap();
    assert_eq!(
        value,
        json!([{
            "rule": "OBJECT_DECLARATION_REMOVED",
            "severity": "breaking",
            "symbol": "p.f",
            "file": "client.go",
            "line": 12,
            "side": "head",
            "message": "public Function p.f was removed",
            "change": "declaration.removed",
            "impact": "callers",
            "package": null,
            "namespace": null,
            "owner": null,
            "kind": "function",
            "name": "f",
            "parameter": null,
            "modifier": null,
            "before": null,
            "after": null,
        }])
    );
}

#[test]
fn ir_check_with_no_findings_prints_an_empty_array() {
    let report = Report::ir(vec![]);
    assert_eq!(Capture::render(&Json, &report), "[]\n");
}
