//! Unit tests for `hit`, kept beside the code they check.

use super::*;
use crate::ir::rule::{Category, Origin, Precision, Severity};
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use crate::ir::taxonomy::Code;

const SPEC: RuleSpec = RuleSpec {
    id: "OBJECT_KIND_CHANGED",
    severity: Severity::Breaking,
    category: Category::Kind,
    codes: &[Code::DeclarationKindChanged],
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
        deprecated: false,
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
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(
        finding.message,
        "Client changed kind from Class to Interface. Code that relies on the old kind fails."
    );
    assert_eq!(finding.line, Some(3));
}

#[test]
fn an_unlocated_hit_has_no_file_or_line() {
    let finding = Hit::at(&symbol())
        .unlocated()
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!((finding.file, finding.line), (None, None));
    assert_eq!(finding.symbol, "pkg.Client");
}

#[test]
fn a_hit_without_extras_fills_only_kind_symbol_and_detail() {
    let finding = Hit::about(&symbol(), "!".into())
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(
        finding.message,
        "Client changed kind from Class to Interface. Code that relies on the old kind fails."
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
        .map(|hit| hit.change("Class", "Interface").into_finding(&SPEC).message)
        .collect();
    assert_eq!(
        messages,
        [
            "Client changed kind from Class to Interface. Code that relies on the old kind fails.",
            "Client changed kind from Class to Interface. Code that relies on the old kind fails.",
        ]
    );
}

#[test]
fn a_named_hit_carries_the_symbol_name_as_its_detail() {
    let finding = Hit::named(&symbol())
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(
        finding.message,
        "Client changed kind from Class to Interface. Code that relies on the old kind fails."
    );
}

#[test]
fn a_hit_located_elsewhere_keeps_its_symbol_and_takes_the_other_location() {
    let member = Symbol::new(
        SymbolRow {
            id: 2,
            qualified: "pkg.Client.Send".into(),
            name: "Send".into(),
            kind: None,
            source_kind: "method".into(),
            visibility: Some("public".into()),
            internal: false,
            deprecated: false,
            parent_id: Some(1),
            parent_name: Some("pkg.Client".into()),
            value: None,
            type_text: None,
            file: Some("Send.cs".into()),
            line: Some(9),
        },
        None,
        false,
        Vec::new(),
    );
    let finding = Hit::about(&symbol(), String::new())
        .located_at(&member)
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(finding.symbol, "pkg.Client");
    assert_eq!(finding.file.as_deref(), Some("Send.cs"));
    assert_eq!(finding.line, Some(9));
}

#[test]
fn first_per_detail_keeps_found_order_and_drops_a_repeated_symbol_and_detail() {
    let hits = Hit::first_per_detail(vec![
        Hit::about(&symbol(), "b".into()),
        Hit::about(&symbol(), "a".into()),
        Hit::about(&symbol(), "b".into()).with_kind("Interface".into()),
        Hit::about(&symbol(), "a".into()).with_symbol("Client"),
    ]);
    let messages: Vec<String> = hits
        .into_iter()
        .map(|hit| hit.change("Class", "Interface").into_finding(&SPEC).message)
        .collect();
    assert_eq!(
        messages,
        [
            "Client changed kind from Class to Interface. Code that relies on the old kind fails.",
            "Client changed kind from Class to Interface. Code that relies on the old kind fails.",
            "Client changed kind from Class to Interface. Code that relies on the old kind fails.",
        ]
    );
}

#[test]
fn a_hit_with_another_symbol_name_keeps_its_kind_and_location() {
    let finding = Hit::at(&symbol())
        .with_symbol("Client.send")
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(finding.symbol, "Client.send");
    assert_eq!(finding.line, Some(3));
    assert_eq!(
        finding.message,
        "Client changed kind from Class to Interface. Code that relies on the old kind fails."
    );
}

/// A public method inside `parent`, declared at `file` and `line` when they are given.
fn declared(
    qualified: &str,
    parent: Option<&str>,
    file: Option<&str>,
    line: Option<i64>,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.into(),
        kind: None,
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: file.map(String::from),
        line,
    };
    Symbol::new(row, None, false, Vec::new())
}

/// The change from `old` to `new`.
fn change(old: Vec<Symbol>, new: Vec<Symbol>) -> Change {
    let side = |symbols: Vec<Symbol>| {
        let public = symbols.iter().map(|s| s.qualified().to_string()).collect();
        Side::new(symbols, public, Default::default())
    };
    Change::of(side(old), side(new))
}

/// The file and line of the finding the hit becomes once it is placed in `change`.
fn placed_at(hit: Hit, change: &Change) -> (Option<String>, Option<i64>) {
    let finding = hit
        .placed(change)
        .change("Class", "Interface")
        .into_finding(&SPEC);
    (finding.file, finding.line)
}

#[test]
fn a_hit_whose_symbol_still_exists_is_placed_at_the_new_snapshot_even_when_the_rule_read_the_old() {
    let old = declared("C::m", Some("C"), Some("old.rs"), Some(1));
    let change = change(
        vec![declared("C::m", Some("C"), Some("old.rs"), Some(1))],
        vec![declared("C::m", Some("C"), Some("new.rs"), Some(2))],
    );
    let finding = Hit::at(&old)
        .placed(&change)
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(
        (finding.file.as_deref(), finding.line, finding.side),
        (Some("new.rs"), Some(2), Some(Origin::Head))
    );
    assert_eq!(
        finding.message,
        "C::m changed kind from Class to Interface. Code that relies on the old kind fails."
    );
}

#[test]
fn an_unlocated_hit_is_placed_at_the_symbol_in_the_new_snapshot() {
    let new = declared("C::m", None, Some("new.rs"), Some(2));
    let change = change(
        vec![],
        vec![declared("C::m", None, Some("new.rs"), Some(2))],
    );
    assert_eq!(
        placed_at(Hit::at(&new).unlocated(), &change),
        (Some("new.rs".into()), Some(2))
    );
}

#[test]
fn a_hit_on_a_removed_method_lands_on_its_own_line_in_the_old_snapshot() {
    let old = declared("C::m", Some("C"), Some("c.rs"), Some(9));
    let change = change(
        vec![
            declared("C", None, Some("c.rs"), Some(1)),
            declared("C::m", Some("C"), Some("c.rs"), Some(9)),
        ],
        vec![declared("C", None, Some("c.rs"), Some(3))],
    );
    let finding = Hit::at(&old)
        .with_symbol("C.m")
        .placed(&change)
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(
        (finding.file.as_deref(), finding.line, finding.side),
        (Some("c.rs"), Some(9), Some(Origin::Base))
    );
    assert_eq!(finding.symbol, "C.m");
}

#[test]
fn a_hit_on_a_removed_symbol_stays_at_the_old_symbol_whatever_the_new_ancestor_says() {
    let old = declared("C::m", Some("C"), Some("c.rs"), Some(9));
    let change = change(
        vec![declared("C::m", Some("C"), Some("c.rs"), Some(9))],
        vec![declared("C", None, Some("c2.rs"), Some(3))],
    );
    assert_eq!(
        placed_at(Hit::at(&old), &change),
        (Some("c.rs".into()), Some(9))
    );
}

#[test]
fn a_hit_located_nowhere_has_no_location() {
    let old = declared("C::m", Some("C"), None, None);
    let change = change(vec![declared("C::m", Some("C"), None, None)], vec![]);
    assert_eq!(placed_at(Hit::at(&old), &change), (None, None));
}

#[test]
fn a_hit_located_at_a_member_keeps_that_location_on_the_head_side() {
    let member = declared("C::m", Some("C"), Some("m.rs"), Some(4));
    let container = declared("C", None, Some("c.rs"), Some(1));
    let change = change(
        vec![declared("C", None, Some("c.rs"), Some(1))],
        vec![declared("C", None, Some("c.rs"), Some(1))],
    );
    let finding = Hit::at(&container)
        .located_at(&member)
        .placed(&change)
        .change("Class", "Interface")
        .into_finding(&SPEC);
    assert_eq!(
        (finding.file.as_deref(), finding.line, finding.side),
        (Some("m.rs"), Some(4), Some(Origin::Head))
    );
}

#[test]
fn a_hit_located_in_the_old_snapshot_keeps_that_location_on_the_base_side() {
    let old = declared("C::m", Some("C"), Some("old.rs"), Some(4));
    let change = change(
        vec![declared("C::m", Some("C"), Some("old.rs"), Some(4))],
        vec![declared("C::m", Some("C"), Some("new.rs"), Some(9))],
    );
    let finding = Hit::at(&old)
        .located_at_base(&old)
        .placed(&change)
        .change("a", "b")
        .into_finding(&SPEC);
    assert_eq!(
        (finding.file.as_deref(), finding.line, finding.side),
        (Some("old.rs"), Some(4), Some(Origin::Base))
    );
}

#[test]
fn a_hit_located_nowhere_keeps_the_side_that_declares_its_symbol() {
    let at = || declared("C::m", Some("C"), None, None);
    let cases = [
        (vec![at()], vec![], Some(Origin::Base)),
        (vec![at()], vec![at()], Some(Origin::Head)),
        (vec![], vec![at()], Some(Origin::Head)),
    ];
    for (old, new, side) in cases {
        let finding = Hit::at(&at())
            .placed(&change(old, new))
            .change("a", "b")
            .into_finding(&SPEC);
        assert_eq!((finding.file, finding.side), (None, side));
    }
}

#[test]
fn a_hit_about_a_symbol_neither_snapshot_declares_has_no_side() {
    let old = declared("C::m", Some("C"), None, None);
    let change = change(vec![], vec![]);
    let finding = Hit::at(&old)
        .placed(&change)
        .change("a", "b")
        .into_finding(&SPEC);
    assert_eq!(finding.side, None);
}

fn removed_case() -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.Category#BOOK".into(),
        name: "BOOK".into(),
        kind: None,
        source_kind: "enum_case".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("pkg.Category".into()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, None, false, Vec::new())
}

fn removal(language: &str) -> String {
    const REMOVED: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };
    let symbol = removed_case();
    Hit::named(&symbol)
        .placed(&change(vec![], vec![]).in_language(language))
        .into_finding(&REMOVED)
        .message
}

#[test]
fn a_removed_java_enum_constant_is_called_an_enum_constant() {
    assert_eq!(
        removal("java"),
        "The enum constant BOOK was removed. Code that uses it fails."
    );
}

#[test]
fn a_removed_enum_case_is_called_what_the_language_calls_it() {
    for (language, word) in [
        ("rust", "variant"),
        ("swift", "case"),
        ("php", "case"),
        ("dart", "enum value"),
        ("python", "enum member"),
    ] {
        assert_eq!(
            removal(language),
            format!("The {word} BOOK was removed. Code that uses it fails.")
        );
    }
}

/// A hit about the container, pinned to a member declared at `file` and `line`, placed in a
/// change whose new snapshot holds both.
fn pinned_precision(file: Option<&str>, line: Option<i64>) -> (Option<i64>, Option<Precision>) {
    let container = declared("C", None, Some("c.rs"), Some(1));
    let member = declared("C::m", Some("C"), file, line);
    let change = change(
        vec![],
        vec![
            declared("C", None, Some("c.rs"), Some(1)),
            declared("C::m", Some("C"), file, line),
        ],
    );
    let finding = Hit::at(&container)
        .located_at(&member)
        .placed(&change)
        .change("a", "b")
        .into_finding(&SPEC);
    (finding.line, finding.precision)
}

#[test]
fn a_pinned_member_with_a_line_is_exact() {
    assert_eq!(
        pinned_precision(Some("c.rs"), Some(4)),
        (Some(4), Some(Precision::Exact))
    );
}

#[test]
fn a_pinned_member_without_a_line_takes_the_line_of_its_type() {
    assert_eq!(
        pinned_precision(Some("c.rs"), None),
        (Some(1), Some(Precision::Enclosing))
    );
}

#[test]
fn a_pinned_member_in_another_file_without_a_line_is_placed_at_the_file() {
    assert_eq!(
        pinned_precision(Some("m.rs"), None),
        (None, Some(Precision::File))
    );
}

#[test]
fn a_pinned_member_without_a_location_is_placed_at_its_container() {
    assert_eq!(
        pinned_precision(None, None),
        (Some(1), Some(Precision::Enclosing))
    );
}

#[test]
fn a_hit_located_nowhere_has_no_precision() {
    let old = declared("C::m", Some("C"), None, None);
    let change = change(vec![declared("C::m", Some("C"), None, None)], vec![]);
    let finding = Hit::at(&old)
        .placed(&change)
        .change("a", "b")
        .into_finding(&SPEC);
    assert_eq!(finding.precision, None);
}
