//! Unit tests for `hit`, kept beside the code they check.

use super::*;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::query::symbol_row::SymbolRow;

const SPEC: RuleSpec = RuleSpec {
    id: "OBJECT_KIND_CHANGED",
    severity: Severity::Breaking,
    category: Category::Kind,
    message: "{kind} {symbol} changed kind to {new_kind}{detail}",
};

fn symbol() -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.Client".into(),
        name: "Client".into(),
        kind: Some("Class".into()),
        source_kind: "class".into(),
        visibility: Some("public".into()),
        internal: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: Some("Client.cs".into()),
        line: Some(3),
    };
    Symbol::new(row, None, false, Vec::new())
}

#[test]
fn extra_placeholders_and_a_replaced_kind_fill_the_message() {
    let finding = Hit::at(&symbol())
        .with_kind("Interface".into())
        .with("new_kind", "Class")
        .into_finding(&SPEC);
    assert_eq!(
        finding.message,
        "Interface pkg.Client changed kind to Class"
    );
    assert_eq!(finding.line, Some(3));
}

#[test]
fn an_unlocated_hit_has_no_file_or_line() {
    let finding = Hit::at(&symbol()).unlocated().into_finding(&SPEC);
    assert_eq!((finding.file, finding.line), (None, None));
    assert_eq!(finding.symbol, "pkg.Client");
}

#[test]
fn a_hit_without_extras_fills_only_kind_symbol_and_detail() {
    let finding = Hit::about(&symbol(), "!".into()).into_finding(&SPEC);
    assert_eq!(
        finding.message,
        "Class pkg.Client changed kind to {new_kind}!"
    );
}

#[test]
fn distinct_hits_are_sorted_by_detail_and_kept_once() {
    let hits = Hit::distinct(vec![
        Hit::about(&symbol(), "b".into()),
        Hit::about(&symbol(), "a".into()),
        Hit::about(&symbol(), "b".into()),
    ]);
    let messages: Vec<String> = hits
        .into_iter()
        .map(|hit| hit.into_finding(&SPEC).message)
        .collect();
    assert_eq!(
        messages,
        [
            "Class pkg.Client changed kind to {new_kind}a",
            "Class pkg.Client changed kind to {new_kind}b",
        ]
    );
}
