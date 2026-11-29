//! json parser tests: target_dump_spans_and_unstored_items_are_kept_in_ext, counts_and_header, deterministic.

use crate::common::*;
use serde_json::Value;
use super_ast::model::Kind;

#[test]
fn target_dump_spans_and_unstored_items_are_kept_in_ext() {
    let s = snap();
    let root = get(&s, "sample_api");
    let raw: Value = serde_json::from_str(SAMPLE).unwrap();
    assert_eq!(root.ext["rustdoc_target"], raw["target"]);
    assert_eq!(root.ext["rustdoc_paths"], raw["paths"]);
    let point = get(&s, "sample_api::MAX");
    assert!(point.ext["rustdoc_item"]["span"]["filename"].is_string());
    assert!(
        !root.ext["rustdoc_index_unstored"]
            .as_object()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn counts_and_header() {
    let s = snap();
    assert_eq!(s.language, "rust");
    assert_eq!(s.package, "sample_api");
    assert_eq!(s.source.format_version.as_deref(), Some("61"));
    assert_eq!(s.symbols.len(), 36);
    let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
    assert_eq!(count(Kind::Package), 2);
    assert_eq!(count(Kind::Struct), 2);
    assert_eq!(count(Kind::Enum), 2);
    assert_eq!(count(Kind::EnumCase), 5);
    assert_eq!(count(Kind::Trait), 1);
    assert_eq!(count(Kind::Method), 5);
    assert_eq!(count(Kind::Macro), 1);
    assert!(s.symbols.windows(2).all(|w| w[0].id < w[1].id));
    assert!(s.symbols.iter().all(|x| x.kind != Kind::Extension));
    assert!(s.symbols.iter().all(|x| x.id.starts_with("sample_api")));
}

#[test]
fn deterministic() {
    assert_eq!(snap(), snap());
}
