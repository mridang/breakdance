//! A record that becomes a class: what the class still has and what it loses.

use super::builders::ty_json;
use super::support::*;
use breakdance::model::Snapshot;
use serde_json::json;

fn record(components: bool) -> Vec<serde_json::Value> {
    let mut out = vec![sym("p.K5", "class", "public", None, &[])];
    if components {
        out.push(sym("p.K5#a", "property", "public", Some("p.K5"), &[]));
        for m in [
            "a()",
            "equals(java.lang.Object)",
            "hashCode()",
            "toString()",
        ] {
            let id = format!("p.K5#{m}");
            out.push(sym(&id, "method", "public", Some("p.K5"), &[]));
        }
    }
    out
}

#[test]
fn a_record_that_becomes_a_class_loses_its_accessor_once_and_no_object_methods() {
    let all = run_all(&snapshot(record(true)), &snapshot(record(false)));
    let rows: Vec<&str> = all.iter().map(|(_, symbol)| symbol.as_str()).collect();
    assert_eq!(rows, ["p.K5#a()"]);
}

#[test]
fn an_overridden_object_method_that_is_dropped_is_not_reported() {
    let class = |with: bool| {
        let mut out = vec![sym("p.C", "class", "public", None, &[])];
        if with {
            out.push(sym("p.C#toString()", "method", "public", Some("p.C"), &[]));
        }
        out
    };
    assert!(run_all(&snapshot(class(true)), &snapshot(class(false))).is_empty());
}

/// A record `p.R` with one component `a` of the given type.
fn retyped(ty: &str) -> Snapshot {
    let signature = |returns: Option<&str>, params: &[&str]| {
        let params: Vec<_> = params.iter().map(|t| ty_json(t)).collect();
        let params: Vec<_> = params
            .into_iter()
            .map(|ty| json!({"name": "a", "kind": "positional", "ty": ty, "optional": false, "default": null}))
            .collect();
        json!({"params": params, "returns": returns.map(ty_json), "throws": []})
    };
    let mut property = sym("p.R#a", "property", "public", Some("p.R"), &[]);
    property["ty"] = ty_json(ty);
    let mut accessor = sym("p.R#a()", "method", "public", Some("p.R"), &[]);
    accessor["signature"] = signature(Some(ty), &[]);
    let id = format!("p.R#<init>({ty})");
    let mut constructor = sym(&id, "constructor", "public", Some("p.R"), &[]);
    constructor["signature"] = signature(None, &[ty]);
    snapshot(vec![
        sym("p.R", "class", "public", None, &["final"]),
        property,
        accessor,
        constructor,
    ])
}

#[test]
fn a_record_component_that_changes_type_is_reported_on_its_constructor_and_its_accessor_only() {
    let rows = run_all(&retyped("int"), &retyped("long"));
    assert_eq!(
        rows,
        [
            (
                "CONSTRUCTOR_DECLARATION_REMOVED".to_string(),
                "p.R#<init>(int)".to_string()
            ),
            ("RETURN_TYPE_CHANGED".to_string(), "p.R#a()".to_string()),
        ]
    );
}

#[test]
fn a_property_without_an_accessor_that_changes_type_is_still_reported() {
    let property = |ty: &str| {
        let mut property = sym("p.C#a", "property", "public", Some("p.C"), &[]);
        property["ty"] = ty_json(ty);
        snapshot(vec![sym("p.C", "class", "public", None, &[]), property])
    };
    assert_eq!(
        run_all(&property("int"), &property("long")),
        [("API_CHANGED".to_string(), "p.C#a".to_string())]
    );
}
