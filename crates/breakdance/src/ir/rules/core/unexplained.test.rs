//! Unit tests for `unexplained`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{HashMap, HashSet};

/// A public symbol with a qualified name, a kind, an optional parent and a declared type.
fn symbol(qualified: &str, kind: &str, parent: Option<&str>, type_text: Option<&str>) -> Symbol {
    with_params(qualified, kind, parent, type_text, Vec::new())
}

/// A public symbol like [`symbol`] with parameters.
fn with_params(
    qualified: &str,
    kind: &str,
    parent: Option<&str>,
    type_text: Option<&str>,
    params: Vec<Param>,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['.', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: None,
        source_kind: kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: type_text.map(String::from),
        file: None,
        line: None,
    };
    Symbol::new(row, Some(None), false, params).with_shape(Shape::default())
}

/// A side holding the symbols, all of them public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

/// Names where every reported symbol also explains the members inside it.
fn all_named(symbols: BTreeSet<&str>) -> Named<'_> {
    Named {
        enclosing: symbols.clone(),
        symbols,
    }
}

/// The details of the change hits, as `detail` strings, for two sets of symbols.
fn changes(old: Vec<Symbol>, new: Vec<Symbol>, reported: &[&str]) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    let named = all_named(reported.iter().copied().collect());
    changed::<Generic>(&change, &named)
        .into_iter()
        .chain(removed::<Generic>(&change, &named))
        .map(|hit| hit.into_finding(&SPEC).message)
        .collect()
}

#[test]
fn a_changed_type_no_rule_reported_is_breaking() {
    let old = vec![symbol(
        "Phase",
        "type_alias",
        None,
        Some("\"verify\" | \"prepare\""),
    )];
    let new = vec![symbol("Phase", "type_alias", None, Some("\"verify\""))];
    assert_eq!(
        changes(old, new, &[]),
        vec![
            "The type of the type alias Phase changed from \"verify\" | \"prepare\" to \"verify\". Code that expects \"verify\" | \"prepare\" fails."
        ]
    );
}

#[test]
fn a_member_dropped_from_an_exported_object_is_breaking() {
    let old = vec![symbol(
        "default",
        "variable",
        None,
        Some("{ prepare: () => void; publish: () => void }"),
    )];
    let new = vec![symbol(
        "default",
        "variable",
        None,
        Some("{ publish: () => void }"),
    )];
    assert_eq!(changes(old, new, &[]).len(), 1);
}

#[test]
fn a_symbol_a_named_rule_reported_is_left_to_that_rule() {
    let old = vec![symbol(
        "Config#tags",
        "property",
        Some("Config"),
        Some("string"),
    )];
    let new = vec![symbol(
        "Config#tags",
        "property",
        Some("Config"),
        Some("number"),
    )];
    assert!(changes(old, new, &["Config#tags"]).is_empty());
}

#[test]
fn a_member_of_a_reported_container_is_left_to_that_rule() {
    let old = vec![
        symbol("Config", "interface", None, None),
        symbol("Config#tags", "property", Some("Config"), Some("string")),
    ];
    let new = vec![
        symbol("Config", "interface", None, None),
        symbol("Config#tags", "property", Some("Config"), Some("number")),
    ];
    assert!(changes(old, new, &["Config"]).is_empty());
}

#[test]
fn a_removed_symbol_no_rule_reported_is_breaking_once() {
    let old = vec![
        symbol("Config", "interface", None, None),
        symbol("Config#tags", "property", Some("Config"), Some("string")),
    ];
    assert_eq!(
        changes(old, Vec::new(), &[]),
        vec!["The interface Config was removed. Code that uses it fails."]
    );
}

#[test]
fn an_added_optional_parameter_is_safe() {
    let optional =
        Param::new(1, "b".into(), Some("number".into())).with_passing(true, String::new(), None);
    let one = vec![Param::new(0, "a".into(), Some("string".into()))];
    let two = vec![Param::new(0, "a".into(), Some("string".into())), optional];
    let old = vec![with_params("f", "function", None, None, one)];
    let new = vec![with_params("f", "function", None, None, two)];
    assert!(changes(old, new, &[]).is_empty());
}

#[test]
fn an_added_required_parameter_is_breaking() {
    let one = vec![Param::new(0, "a".into(), Some("string".into()))];
    let two = vec![
        Param::new(0, "a".into(), Some("string".into())),
        Param::new(1, "b".into(), Some("number".into())),
    ];
    let old = vec![with_params("f", "function", None, None, one)];
    let new = vec![with_params("f", "function", None, None, two)];
    assert_eq!(
        changes(old, new, &[]),
        vec!["The function f has a new parameter b. Calls written for the old signature can fail."]
    );
}

#[test]
fn generic_safe_changes_are_the_ones_safe_in_every_language() {
    let plain = symbol("f", "function", None, None);
    let pair = SymbolPair {
        old: &plain,
        new: &plain,
    };
    let safe = |field: Field, before: &str, after: &str| {
        Generic::safe(&FieldChange::new(field, before, after), pair)
    };
    assert!(safe(Field::ModifierRemoved, "final", ""));
    assert!(!safe(Field::ModifierRemoved, "static", ""));
    assert!(safe(Field::SupertypeAdded, "", "extends Base"));
    assert!(!safe(Field::SupertypeRemoved, "extends Base", ""));
    assert!(safe(Field::Visibility, "protected", "public"));
    assert!(!safe(Field::Visibility, "public", "protected"));
    assert!(safe(Field::ParamDefault(0), "1", "2"));
    assert!(!safe(Field::Type, "string", "number"));
}

/// A coverage that counts a removed supertype as safe when the new version still declares it.
struct StillDeclared;

impl Coverage for StillDeclared {
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let name = field.before().rsplit(' ').next().unwrap_or("");
        (*field.field() == Field::SupertypeRemoved && change.head().declares(name))
            || Generic::safe(field, pair)
    }
}

#[test]
fn a_language_can_judge_a_field_change_with_the_whole_change() {
    let shape = Shape::new(
        Default::default(),
        vec![("extends".to_string(), "Base".to_string())],
        Vec::new(),
        Default::default(),
    );
    let derived = symbol("Derived", "class", None, None).with_shape(shape);
    let old = side(vec![derived, symbol("Base", "class", None, None)]);
    let new = side(vec![
        symbol("Derived", "class", None, None),
        symbol("Base", "class", None, None),
    ]);
    let change = Change::of(old, new);
    let named = all_named(BTreeSet::new());
    assert!(changed::<StillDeclared>(&change, &named).is_empty());
    assert_eq!(changed::<Generic>(&change, &named).len(), 1);
}

/// A coverage whose named rules report a symbol by its bare name.
struct BareNames;

impl Coverage for BareNames {
    fn names(symbol: &Symbol) -> Vec<String> {
        vec![symbol.name().to_string()]
    }
}

#[test]
fn a_symbol_reported_under_another_name_the_language_gives_is_left_to_that_rule() {
    let old = vec![symbol("pkg.Config#tags", "property", None, Some("string"))];
    let new = vec![symbol("pkg.Config#tags", "property", None, Some("number"))];
    let change = Change::of(side(old), side(new));
    let named = all_named(BTreeSet::from(["tags"]));
    assert!(changed::<BareNames>(&change, &named).is_empty());
    assert_eq!(changed::<Generic>(&change, &named).len(), 1);
}

/// A coverage that says no rule's finding on a container accounts for the members inside it.
struct Isolated;

impl Coverage for Isolated {
    fn explains_members(_rule: &str) -> bool {
        false
    }
}

#[test]
fn a_member_of_a_container_whose_finding_does_not_explain_members_is_still_reported() {
    let old = vec![
        symbol("Config", "interface", None, None),
        symbol("Config#tags", "property", Some("Config"), Some("string")),
    ];
    let new = vec![
        symbol("Config", "interface", None, None),
        symbol("Config#tags", "property", Some("Config"), Some("number")),
    ];
    let change = Change::of(side(old), side(new));
    let named = Named {
        symbols: BTreeSet::from(["Config"]),
        enclosing: BTreeSet::new(),
    };
    assert_eq!(changed::<Isolated>(&change, &named).len(), 1);
}

#[test]
fn a_removed_parent_is_named_without_its_relation() {
    let kept = |relations: Vec<(&str, &str)>| {
        let relations = relations
            .into_iter()
            .map(|(relation, name)| (relation.to_string(), name.to_string()))
            .collect();
        symbol("Printer", "struct", None, None).with_shape(Shape::new(
            Default::default(),
            relations,
            Vec::new(),
            Default::default(),
        ))
    };
    let messages = changes(
        vec![kept(vec![("implements", "Display")])],
        vec![kept(Vec::new())],
        &[],
    );
    assert_eq!(
        messages,
        vec![
            "The struct Printer no longer extends or implements Display. Code that uses it that way fails."
        ]
    );
    let added = changes(
        vec![kept(Vec::new())],
        vec![kept(vec![("implements", "Display")])],
        &[],
    );
    assert!(
        added.iter().all(|m| !m.contains("implements Display")),
        "{added:?}"
    );
}
