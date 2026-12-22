//! The extension constraint rule: a member of a constrained extension is offered to fewer types.

use crate::common::{doc_findings, render_module, render_page};
use serde_json::json;

/// The structure `Box` with the member `same()` of an extension whose constraints read
/// `constraints`, or of an unconstrained one when there are none.
fn boxed(constraints: Option<&str>) -> Vec<String> {
    let (subject, rest) = constraints
        .map(|c| c.split_once(" conforms to ").unwrap_or((c, "")))
        .unwrap_or(("", ""));
    let metadata = match constraints {
        Some(text) if text.contains(" conforms to ") => json!({"conformance": {"constraints": [
            {"type": "codeVoice", "code": subject},
            {"type": "text", "text": " conforms to "},
            {"type": "codeVoice", "code": rest},
            {"type": "text", "text": "."},
        ]}}),
        Some(text) => json!({"conformance": {"constraints": [{"type": "text", "text": text}]}}),
        None => json!({}),
    };
    vec![
        render_module(),
        render_page(
            &["Box"],
            "Structure",
            &[("keyword", "struct"), ("text", " "), ("identifier", "Box")],
            json!({}),
        ),
        render_page(
            &["Box", "same()"],
            "Instance Method",
            &[
                ("keyword", "func"),
                ("text", " "),
                ("identifier", "same"),
                ("text", "()"),
            ],
            metadata,
        ),
    ]
}

fn rows(old: Option<&str>, new: Option<&str>) -> Vec<(&'static str, String)> {
    doc_findings(&boxed(old), &boxed(new))
        .into_iter()
        .map(|f| (f.rule, f.message))
        .collect()
}

#[test]
fn a_stronger_protocol_gives_one_finding_with_both_constraints() {
    let found = rows(
        Some("Element conforms to Equatable"),
        Some("Element conforms to Hashable"),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "EXTENSION_CONSTRAINT_ADDED");
    assert!(
        found[0].1.contains("Element conforms to Equatable"),
        "{found:?}"
    );
    assert!(
        found[0].1.contains("Element conforms to Hashable"),
        "{found:?}"
    );
}

#[test]
fn an_unrelated_protocol_gives_one_finding() {
    let found = rows(
        Some("Element conforms to Equatable"),
        Some("Element conforms to Codable"),
    );
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_constraint_that_is_added_gives_one_finding() {
    let found = rows(None, Some("Element conforms to Equatable"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "EXTENSION_CONSTRAINT_ADDED");
}

#[test]
fn a_looser_or_removed_constraint_gives_no_finding() {
    assert!(
        rows(
            Some("Element conforms to Hashable"),
            Some("Element conforms to Equatable")
        )
        .is_empty()
    );
    assert!(rows(Some("Element conforms to Equatable"), None).is_empty());
}

#[test]
fn a_constraint_that_stays_gives_no_finding() {
    assert!(
        rows(
            Some("Element conforms to Equatable"),
            Some("Element conforms to Equatable")
        )
        .is_empty()
    );
    assert!(rows(None, None).is_empty());
}

#[test]
fn a_constraint_on_another_type_gives_one_finding() {
    let found = rows(
        Some("Element conforms to Equatable"),
        Some("Key conforms to Equatable"),
    );
    assert_eq!(found.len(), 1, "{found:?}");
}
