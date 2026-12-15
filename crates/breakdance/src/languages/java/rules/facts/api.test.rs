//! Unit tests for `api`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use std::collections::HashMap;

fn declared(id: i64, qualified: &str, kind: &str, parent: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['.', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: Some(kind.into()),
        source_kind: kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, None, false, Vec::new())
}

fn side(symbols: Vec<Symbol>) -> Side {
    let public = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

fn class_with_members() -> Vec<Symbol> {
    vec![
        declared(1, "p.C", "class", None),
        declared(2, "p.C#C()", "constructor", Some("p.C")),
        declared(3, "p.C#run()", "method", Some("p.C")),
    ]
}

#[test]
fn the_members_of_a_class_that_is_gone_are_not_removed_one_by_one() {
    let change = Change::of(side(class_with_members()), side(vec![]));
    assert!(change.removed(|_, _| true).is_empty());
}

#[test]
fn a_member_removed_from_a_class_that_stays_is_removed() {
    let mut kept = class_with_members();
    kept.pop();
    let change = Change::of(side(class_with_members()), side(kept));
    let gone = change.removed(|_, own| own);
    let names: Vec<&str> = gone.iter().map(|(_, member)| member.qualified()).collect();
    assert_eq!(names, ["p.C#run()"]);
}
