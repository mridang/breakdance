//! Unit tests for `object_declaration_removed`, kept beside the code they check.

use super::ObjectDeclarationRemoved;
use crate::ir::rule::Finding;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::{Change, Compare};
use std::collections::{HashMap, HashSet};

/// A public symbol declared at `file` and `line`, inside `parent` when one is given.
fn declared(
    id: i64,
    qualified: &str,
    source_kind: &str,
    parent: Option<&str>,
    file: &str,
    line: i64,
) -> Symbol {
    let row = SymbolRow {
        id,
        qualified: qualified.into(),
        name: qualified.rsplit("::").next().unwrap_or(qualified).into(),
        kind: None,
        source_kind: source_kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: Some(file.into()),
        line: Some(line),
    };
    Symbol::new(row, None, false, Vec::new())
}

fn side(symbols: Vec<Symbol>) -> Side {
    Side::new(symbols, HashSet::new(), HashMap::new())
}

/// The findings the rule reports for the change from `old` to `new`, each placed as the core
/// places it.
fn findings(old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<Finding> {
    let change = Change::of(side(old), side(new));
    ObjectDeclarationRemoved::hits(&change)
        .into_iter()
        .map(|hit| {
            hit.placed(&change)
                .into_finding(&ObjectDeclarationRemoved::SPEC)
        })
        .collect()
}

/// The symbol, file and line of each finding, in the order they were reported.
fn located(findings: &[Finding]) -> Vec<(&str, Option<&str>, Option<i64>)> {
    findings
        .iter()
        .map(|f| (f.symbol.as_str(), f.file.as_deref(), f.line))
        .collect()
}

#[test]
fn a_removed_member_keeps_its_own_line_in_the_old_snapshot() {
    let found = findings(
        vec![
            declared(1, "C", "class", None, "c.rs", 1),
            declared(2, "C::m", "method", Some("C"), "c.rs", 5),
        ],
        vec![declared(3, "C", "class", None, "c2.rs", 3)],
    );
    assert_eq!(located(&found), [("C::m", Some("c.rs"), Some(5))]);
}

#[test]
fn a_removed_top_level_symbol_keeps_its_own_line_in_the_old_snapshot() {
    let found = findings(
        vec![
            declared(1, "m", "module", None, "m.rs", 1),
            declared(2, "m::f", "function", Some("m"), "m.rs", 4),
        ],
        vec![declared(3, "m", "module", None, "m2.rs", 2)],
    );
    assert_eq!(located(&found), [("m::f", Some("m.rs"), Some(4))]);
}

#[test]
fn a_removed_symbol_with_no_surviving_ancestor_keeps_its_old_location() {
    let found = findings(
        vec![
            declared(1, "C", "class", None, "c.rs", 1),
            declared(2, "C::m", "method", Some("C"), "c.rs", 5),
        ],
        vec![declared(3, "D", "class", None, "d.rs", 9)],
    );
    assert_eq!(
        located(&found),
        [
            ("C", Some("c.rs"), Some(1)),
            ("C::m", Some("c.rs"), Some(5)),
        ]
    );
}
