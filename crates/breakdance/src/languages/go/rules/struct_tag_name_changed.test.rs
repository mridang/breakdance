//! Unit tests for the STRUCT_TAG_NAME_CHANGED rule, kept beside the code they check.

use super::*;
use crate::ir::rule::Finding;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public field of `Item` with the given name and raw struct tag, or no tag.
fn field(name: &str, tag: Option<&str>) -> Symbol {
    let qualified = format!("m.Item.{name}");
    let row = SymbolRow {
        id: 1,
        qualified: qualified.clone(),
        name: name.into(),
        kind: None,
        source_kind: "field".into(),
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
    let attributes: BTreeMap<String, String> = tag
        .map(|tag| ("ext.tag".to_string(), serde_json::to_string(tag).unwrap()))
        .into_iter()
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), Vec::new(), attributes);
    Symbol::new(row, Some(None), false, Vec::new()).with_shape(shape)
}

/// A side holding the one field; the field is public.
fn side(symbol: Symbol) -> Side {
    let public: HashSet<String> = [symbol.qualified().to_string()].into_iter().collect();
    Side::new(vec![symbol], public, HashMap::new())
}

/// The findings the rule reports for the old and the new field, each checked for its facts.
fn findings(old: Symbol, new: Symbol) -> Vec<Finding> {
    let change = Change::of(side(old), side(new));
    StructTagNameChanged::hits(&change)
        .into_iter()
        .map(|hit| {
            let finding = hit.into_finding(&StructTagNameChanged::SPEC);
            assert!(
                finding.facts.missing().is_empty(),
                "{:?}",
                finding.facts.missing()
            );
            assert!(
                StructTagNameChanged::SPEC
                    .codes
                    .contains(&finding.facts.code)
            );
            finding
        })
        .collect()
}

/// The messages of the findings the rule reports for the old and the new field.
fn messages(old: Symbol, new: Symbol) -> Vec<String> {
    findings(old, new)
        .into_iter()
        .map(|finding| finding.message)
        .collect()
}

#[test]
fn a_tag_value_is_read_by_its_key() {
    let tag = r#"json:"a,omitempty" yaml:"b""#;
    assert_eq!(tag_value(tag, "json"), Some("a,omitempty"));
    assert_eq!(tag_value(tag, "yaml"), Some("b"));
    assert_eq!(tag_value(tag, "xml"), None);
}

#[test]
fn a_field_without_a_tag_is_named_by_its_field_name() {
    assert_eq!(
        wire_name(&field("Title", None), "json").as_deref(),
        Some("Title")
    );
}

#[test]
fn a_tag_with_an_empty_name_is_named_by_its_field_name() {
    let symbol = field("Title", Some(r#"json:",omitempty""#));
    assert_eq!(wire_name(&symbol, "json").as_deref(), Some("Title"));
}

#[test]
fn a_dash_tag_leaves_the_field_out_of_the_format() {
    let symbol = field("Title", Some(r#"json:"-""#));
    assert_eq!(wire_name(&symbol, "json"), None);
}

#[test]
fn a_renamed_json_name_is_reported() {
    let old = field(
        "FrameOptions",
        Some(r#"`json:"x-frame-options,omitempty"`"#),
    );
    let new = field("FrameOptions", Some(r#"`json:"frame-options,omitempty"`"#));
    assert_eq!(
        messages(old, new),
        [
            "The field FrameOptions was renamed from x-frame-options to frame-options. Code that uses the old name fails."
                .to_string()
        ]
    );
}

#[test]
fn a_renamed_yaml_name_is_reported() {
    let old = field("Title", Some(r#"`yaml:"title"`"#));
    let new = field("Title", Some(r#"`yaml:"heading"`"#));
    assert_eq!(
        messages(old, new),
        [
            "The field Title was renamed from title to heading. Code that uses the old name fails."
                .to_string()
        ]
    );
}

#[test]
fn a_changed_option_alone_is_not_reported() {
    let old = field("Title", Some(r#"`json:"title"`"#));
    let new = field("Title", Some(r#"`json:"title,omitempty"`"#));
    assert!(messages(old, new).is_empty());
}

#[test]
fn a_removed_tag_is_reported_under_the_field_name() {
    let old = field("Title", Some(r#"`json:"heading"`"#));
    let new = field("Title", None);
    assert_eq!(
        messages(old, new),
        [
            "The field Title was renamed from heading to Title. Code that uses the old name fails."
                .to_string()
        ]
    );
}

#[test]
fn a_field_taken_out_of_the_format_is_reported_as_none() {
    let taken_out = || {
        findings(
            field("Title", Some(r#"`json:"title"`"#)),
            field("Title", Some(r#"`json:"-"`"#)),
        )
    };
    assert_eq!(
        taken_out()[0].message,
        "The field Title was removed. Code that uses it fails."
    );
    let facts = &taken_out()[0].facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.before.as_deref(), Some("title"));
    assert_eq!(facts.after, None);
}

#[test]
fn a_renamed_name_is_reported_as_a_renamed_declaration() {
    let old = field("Title", Some(r#"`json:"title"`"#));
    let new = field("Title", Some(r#"`json:"heading"`"#));
    let facts = &findings(old, new)[0].facts;
    assert_eq!(facts.code, Code::DeclarationRenamed);
    assert_eq!(facts.before.as_deref(), Some("title"));
    assert_eq!(facts.after.as_deref(), Some("heading"));
}

#[test]
fn a_field_with_no_name_before_is_not_reported() {
    let old = field("Title", Some(r#"`json:"-"`"#));
    let new = field("Title", Some(r#"`json:"heading"`"#));
    assert!(messages(old, new).is_empty());
}
