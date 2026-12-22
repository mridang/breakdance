//! Unit tests for the Swift pairing of successors, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{BTreeMap, HashMap, HashSet};

/// A public method `qualified` named `name` in `parent`, whose parameters are `(label, default)`.
fn method(qualified: &str, name: &str, parent: &str, params: &[(&str, Option<&str>)]) -> Symbol {
    method_with(&[], qualified, name, parent, params)
}

/// Like [`method`], with the given modifier keywords such as `open`.
fn method_with(
    modifiers: &[&str],
    qualified: &str,
    name: &str,
    parent: &str,
    params: &[(&str, Option<&str>)],
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: name.into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some(parent.into()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let labels: Vec<String> = params.iter().map(|(label, _)| label.to_string()).collect();
    let attributes = BTreeMap::from([(
        "ext.param_labels".to_string(),
        serde_json::to_string(&labels).unwrap_or_default(),
    )]);
    let params = params
        .iter()
        .zip(0..)
        .map(|((label, default), position)| {
            Param::new(position, label.to_string(), Some("Bool".into())).with_passing(
                default.is_some(),
                "keyword_only".into(),
                default.map(String::from),
            )
        })
        .collect();
    let modifiers = modifiers.iter().map(|word| word.to_string()).collect();
    let shape = Shape::new(modifiers, Vec::new(), Vec::new(), attributes);
    Symbol::new(row, Some(None), false, params).with_shape(shape)
}

/// A public container `qualified` of the given source kind.
fn container(qualified: &str, source_kind: &str) -> Symbol {
    container_with(&[], qualified, source_kind)
}

/// Like [`container`], with the given modifier keywords such as `open`.
fn container_with(modifiers: &[&str], qualified: &str, source_kind: &str) -> Symbol {
    let row = SymbolRow {
        id: 2,
        qualified: qualified.into(),
        name: qualified.rsplit('.').next().unwrap_or(qualified).into(),
        kind: None,
        source_kind: source_kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let modifiers = modifiers.iter().map(|word| word.to_string()).collect();
    let shape = Shape::new(modifiers, Vec::new(), Vec::new(), BTreeMap::new());
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// A side holding the symbols, all of them public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

const CONTAINER: &str = "Compose.DockerCompose";
const OLD: &str = "Compose.DockerCompose.stop(down:)";
const NEW: &str = "Compose.DockerCompose.stop(down:removeOrphans:)";

/// The old `stop(down:)` against a new snapshot holding the given callables of the same container.
fn stop_change(new: Vec<Symbol>) -> Change {
    let old = vec![
        container(CONTAINER, "struct"),
        method(OLD, "stop", CONTAINER, &[("down", Some("true"))]),
    ];
    let mut sides = vec![container(CONTAINER, "struct")];
    sides.extend(new);
    Change::of(side(old), side(sides))
}

#[test]
fn a_defaulted_addition_takes_over_the_old_method() {
    let change = stop_change(vec![method(
        NEW,
        "stop",
        CONTAINER,
        &[("down", Some("true")), ("removeOrphans", Some("false"))],
    )]);
    let pairs = change.pairs_with_successors();
    let successor = pairs
        .iter()
        .find(|pair| pair.old.qualified() == OLD)
        .map(|pair| pair.new.qualified());
    assert_eq!(successor, Some(NEW));
    assert!(change.unpublished_without_successors().is_empty());
}

#[test]
fn a_required_addition_is_no_successor() {
    let change = stop_change(vec![method(
        NEW,
        "stop",
        CONTAINER,
        &[("down", Some("true")), ("removeOrphans", None)],
    )]);
    assert_eq!(change.unpublished_without_successors().len(), 1);
}

#[test]
fn a_changed_label_is_no_successor() {
    let change = stop_change(vec![method(
        "Compose.DockerCompose.stop(force:removeOrphans:)",
        "stop",
        CONTAINER,
        &[("force", Some("true")), ("removeOrphans", Some("false"))],
    )]);
    assert_eq!(change.unpublished_without_successors().len(), 1);
}

#[test]
fn two_matching_callables_are_no_successor() {
    let change = stop_change(vec![
        method(
            "Compose.DockerCompose.stop(down:a:)",
            "stop",
            CONTAINER,
            &[("down", Some("true")), ("a", Some("1"))],
        ),
        method(
            "Compose.DockerCompose.stop(down:b:)",
            "stop",
            CONTAINER,
            &[("down", Some("true")), ("b", Some("2"))],
        ),
    ]);
    assert_eq!(change.unpublished_without_successors().len(), 1);
}

#[test]
fn a_protocol_requirement_is_no_successor() {
    let old = vec![
        container(CONTAINER, "interface"),
        method(OLD, "stop", CONTAINER, &[("down", Some("true"))]),
    ];
    let new = vec![
        container(CONTAINER, "interface"),
        method(
            NEW,
            "stop",
            CONTAINER,
            &[("down", Some("true")), ("removeOrphans", Some("false"))],
        ),
    ];
    let change = Change::of(side(old), side(new));
    assert_eq!(change.unpublished_without_successors().len(), 1);
}

#[test]
fn an_open_method_gaining_a_defaulted_parameter_is_no_successor() {
    let old = vec![
        container(CONTAINER, "struct"),
        method_with(&["open"], OLD, "stop", CONTAINER, &[("down", Some("true"))]),
    ];
    let new = vec![
        container(CONTAINER, "struct"),
        method_with(
            &["open"],
            NEW,
            "stop",
            CONTAINER,
            &[("down", Some("true")), ("removeOrphans", Some("false"))],
        ),
    ];
    let change = Change::of(side(old), side(new));
    assert_eq!(change.unpublished_without_successors().len(), 1);
}

#[test]
fn a_method_of_an_open_class_gaining_a_defaulted_parameter_is_no_successor() {
    let old = vec![
        container_with(&["open"], CONTAINER, "struct"),
        method(OLD, "stop", CONTAINER, &[("down", Some("true"))]),
    ];
    let new = vec![
        container_with(&["open"], CONTAINER, "struct"),
        method(
            NEW,
            "stop",
            CONTAINER,
            &[("down", Some("true")), ("removeOrphans", Some("false"))],
        ),
    ];
    let change = Change::of(side(old), side(new));
    assert_eq!(change.unpublished_without_successors().len(), 1);
}

const VERSION: &str = "Core.Version";
const GE: &str = "Core.Version.>=(_:_:)";

/// A public operator `>=` of `Version` whose parameters have the given written types, marked as
/// inherited when `inherited` is set.
fn operator(types: &[&str], inherited: bool) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: GE.into(),
        name: ">=".into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some(VERSION.into()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let params = types
        .iter()
        .zip(0..)
        .map(|(ty, at)| Param::new(at, "_".to_string(), Some(ty.to_string())))
        .collect();
    let attributes = BTreeMap::from([("ext.synthesized".to_string(), inherited.to_string())]);
    let shape = Shape::new(Default::default(), Vec::new(), Vec::new(), attributes);
    Symbol::new(row, Some(None), false, params).with_shape(shape)
}

/// The change from an old `>=` to a new one, each with its container.
fn operator_change(old: Symbol, new: Symbol) -> Change {
    Change::of(
        side(vec![container(VERSION, "struct"), old]),
        side(vec![container(VERSION, "struct"), new]),
    )
}

/// How many pairs the change gives for the operator.
fn operator_pairs(change: &Change) -> usize {
    let pairs = change.pairs_with_successors();
    pairs
        .iter()
        .filter(|pair| pair.old.qualified() == GE)
        .count()
}

#[test]
fn an_overload_left_with_only_the_inherited_operator_is_removed() {
    let change = operator_change(
        operator(&["Version", "String"], false),
        operator(&["Self", "Self"], true),
    );
    assert_eq!(operator_pairs(&change), 0);
    let gone = change.unpublished_without_successors();
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].qualified(), GE);
}

#[test]
fn an_inherited_operator_with_the_same_parameters_is_no_removal() {
    let change = operator_change(
        operator(&["Version", "Version"], false),
        operator(&["Self", "Self"], true),
    );
    assert_eq!(operator_pairs(&change), 1);
    assert!(change.unpublished_without_successors().is_empty());
}

#[test]
fn a_declared_operator_with_other_parameters_is_no_removal() {
    let change = operator_change(
        operator(&["Version", "String"], false),
        operator(&["Version", "Int"], false),
    );
    assert_eq!(operator_pairs(&change), 1);
    assert!(change.unpublished_without_successors().is_empty());
}

#[test]
fn an_inherited_operator_the_new_snapshot_lacks_is_no_removal() {
    let change = Change::of(
        side(vec![
            container(VERSION, "struct"),
            operator(&["Self", "Self"], true),
        ]),
        side(vec![container(VERSION, "struct")]),
    );
    assert!(change.unpublished_without_successors().is_empty());
}

#[test]
fn a_declared_operator_the_new_snapshot_lacks_is_a_removal() {
    let change = Change::of(
        side(vec![
            container(VERSION, "struct"),
            operator(&["Version", "Version"], false),
        ]),
        side(vec![container(VERSION, "struct")]),
    );
    assert_eq!(change.unpublished_without_successors().len(), 1);
}
