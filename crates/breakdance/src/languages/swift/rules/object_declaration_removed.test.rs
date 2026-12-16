//! Unit tests for `object_declaration_removed`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{BTreeMap, HashMap, HashSet};

/// A public `stop` method of `Compose.DockerCompose` whose parameters are `(label, default)`.
fn stop(qualified: &str, params: &[(&str, Option<&str>)]) -> Symbol {
    stop_with(&[], qualified, params)
}

/// Like [`stop`], with the given modifier keywords such as `open`.
fn stop_with(modifiers: &[&str], qualified: &str, params: &[(&str, Option<&str>)]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: "stop".into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("Compose.DockerCompose".into()),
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

/// A side holding the symbols, all of them public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

const OLD: &str = "Compose.DockerCompose.stop(down:)";
const NEW: &str = "Compose.DockerCompose.stop(down:removeOrphans:)";

#[test]
fn a_defaulted_addition_is_not_a_removal() {
    let change = Change::of(
        side(vec![stop(OLD, &[("down", Some("true"))])]),
        side(vec![stop(
            NEW,
            &[("down", Some("true")), ("removeOrphans", Some("false"))],
        )]),
    );
    assert!(ObjectDeclarationRemoved::hits(&change).is_empty());
}

#[test]
fn an_open_method_gaining_a_defaulted_parameter_is_still_a_removal() {
    let change = Change::of(
        side(vec![stop_with(&["open"], OLD, &[("down", Some("true"))])]),
        side(vec![stop_with(
            &["open"],
            NEW,
            &[("down", Some("true")), ("removeOrphans", Some("false"))],
        )]),
    );
    assert_eq!(ObjectDeclarationRemoved::hits(&change).len(), 1);
}

#[test]
fn a_required_addition_is_still_a_removal() {
    let change = Change::of(
        side(vec![stop(OLD, &[("down", Some("true"))])]),
        side(vec![stop(
            NEW,
            &[("down", Some("true")), ("removeOrphans", None)],
        )]),
    );
    assert_eq!(ObjectDeclarationRemoved::hits(&change).len(), 1);
}

/// A public `>=` of `Core.Version`, declared at `file` and `line`, marked as inherited when
/// `inherited` is set.
fn operator(types: &[&str], inherited: bool, file: Option<&str>, line: Option<i64>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "Core.Version.>=(_:_:)".into(),
        name: ">=".into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("Core.Version".into()),
        value: None,
        type_text: None,
        file: file.map(String::from),
        line,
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

#[test]
fn an_overload_replaced_by_an_inherited_operator_is_placed_in_the_old_snapshot() {
    let old = operator(&["Version", "String"], false, Some("V.swift"), Some(115));
    let change = Change::of(
        side(vec![old]),
        side(vec![operator(
            &["Self", "Self"],
            true,
            Some("V.swift"),
            None,
        )]),
    );
    let hits = ObjectDeclarationRemoved::hits(&change);
    assert_eq!(hits.len(), 1);
    for hit in hits {
        let finding = hit
            .placed(&change)
            .into_finding(&ObjectDeclarationRemoved::SPEC);
        assert_eq!(
            (
                finding.file.as_deref(),
                finding.line,
                finding.side.map(|s| s.as_str())
            ),
            (Some("V.swift"), Some(115), Some("base"))
        );
    }
}
