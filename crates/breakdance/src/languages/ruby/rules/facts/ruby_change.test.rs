//! Unit tests for `ruby_change`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public or private symbol with the given supertype relations and superclass.
fn symbol(
    id: i64,
    qualified: &str,
    visibility: &str,
    relations: &[(&str, &str)],
    superclass: Option<&str>,
) -> Symbol {
    let row = SymbolRow {
        id,
        qualified: qualified.into(),
        name: qualified.rsplit(['#', '.', ':']).next().unwrap().into(),
        kind: None,
        source_kind: "class".into(),
        visibility: Some(visibility.into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let relations = relations
        .iter()
        .map(|(r, t)| (r.to_string(), t.to_string()))
        .collect();
    let attributes: BTreeMap<String, String> = superclass
        .map(|sc| ("ext.superclass".to_string(), format!("\"{sc}\"")))
        .into_iter()
        .collect();
    let shape = Shape::new(BTreeSet::new(), relations, Vec::new(), attributes);
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// A side holding the symbols, all of them public in the sense the side tracks.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

/// A class `A` that includes `Util`, a subclass `B` of `A`, and an unrelated class `C`.
#[test]
fn a_supertype_is_listed_on_the_class_or_an_ancestor() {
    let new = side(vec![
        symbol(1, "A", "public", &[("includes", "Util")], None),
        symbol(2, "B", "public", &[], Some("A")),
        symbol(3, "C", "public", &[], None),
    ]);
    let change = Change::of(side(vec![]), new);
    let ruby = RubyChange::of(&change);
    assert!(ruby.lists_supertype("A", "includes", "Util"));
    assert!(ruby.lists_supertype("B", "includes", "Util"));
    assert!(!ruby.lists_supertype("C", "includes", "Util"));
    assert!(!ruby.lists_supertype("A", "extends", "Util"));
}

#[test]
fn a_class_is_still_each_class_it_inherits_from() {
    let new = side(vec![
        symbol(1, "Base", "public", &[], Some("IOError")),
        symbol(2, "Sub", "public", &[], Some("Base")),
        symbol(3, "Loop", "public", &[], Some("Loop")),
    ]);
    let change = Change::of(side(vec![]), new);
    let ruby = RubyChange::of(&change);
    for (class, ancestor) in [
        ("RuntimeError", "StandardError"),
        ("FrozenError", "StandardError"),
        ("::KeyError", "IndexError"),
        ("NotImplementedError", "Exception"),
        ("Sub", "Base"),
        ("Sub", "StandardError"),
    ] {
        assert!(ruby.is_subclass_of(class, ancestor), "{class} < {ancestor}");
    }
    for (class, ancestor) in [
        ("StandardError", "RuntimeError"),
        ("NotImplementedError", "StandardError"),
        ("Unknown", "StandardError"),
        ("Loop", "StandardError"),
    ] {
        assert!(
            !ruby.is_subclass_of(class, ancestor),
            "{class} < {ancestor}"
        );
    }
}

/// A member that is private on either side gets no api hit, and a public one gets one.
#[test]
fn a_private_member_on_either_side_gets_no_api_hits() {
    let public = || symbol(1, "A#m", "public", &[], None);
    let private = || symbol(1, "A#m", "private", &[], None);
    let hit = |pair: SymbolPair<'_>| vec![RubyChange::hit(pair)];
    let kept = Change::of(side(vec![public()]), side(vec![public()]));
    assert_eq!(RubyChange::of(&kept).api_hits(hit).len(), 1);
    let narrowed = Change::of(side(vec![public()]), side(vec![private()]));
    assert!(RubyChange::of(&narrowed).api_hits(hit).is_empty());
    let widened = Change::of(side(vec![private()]), side(vec![public()]));
    assert!(RubyChange::of(&widened).api_hits(hit).is_empty());
}
