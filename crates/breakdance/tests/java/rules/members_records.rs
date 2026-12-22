//! A record that becomes a class: what the class still has and what it loses.

use super::support::*;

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
