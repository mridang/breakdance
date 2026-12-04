use super::index::Index;
use super::leaf::{Leaf, walk_html, walk_json};
use super::*;
use crate::adapters;
use crate::adapters::InputFormat;
use crate::store::RawInput;
use crate::store::Store;
use serde_json::Value;

fn stored(language: &str, format: InputFormat, text: &str) -> (Store, i64) {
    let snap = adapters::adapt_with(language, format, &[text]).unwrap();
    let mut store = Store::in_memory().unwrap();
    let raw = RawInput {
        name: "in".into(),
        bytes: text.as_bytes().to_vec(),
    };
    let id = store.put(&snap, format, &[raw]).unwrap();
    (store, id)
}

#[test]
fn json_paths_collapse_arrays_and_nest_objects() {
    let mut out = Vec::new();
    walk_json(
        &serde_json::json!({"a": [{"b": "x"}], "c": {"d": 1}, "e": true}),
        String::new(),
        &mut out,
    );
    let paths: Vec<_> = out.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(paths, ["a[].b", "c.d", "e"]);
}

#[test]
fn a_value_found_nowhere_in_the_rows_is_reported_with_its_path() {
    let text = include_str!("../../../tests/fixtures/dart/samples/leakdemo.json");
    let (store, id) = stored("dart", InputFormat::Json, text);
    let report = audit(&store, id).unwrap();
    assert!(report.examined > 0);
    let name = report
        .missing
        .iter()
        .find(|m| m.path == "types[].qualifiedName");
    assert!(name.is_none(), "qualified names are stored as ids");
    let mut doc: Value = serde_json::from_str(text).unwrap();
    doc["zzTop"] = Value::String("top-sentinel".into());
    doc["classes"][0]["zzTampered"] = Value::String("unmapped-sentinel".into());
    let tampered = doc.to_string();
    let (store, id) = stored("dart", InputFormat::Json, &tampered);
    let r = audit(&store, id).unwrap();
    let m = r
        .missing
        .iter()
        .find(|m| m.path.ends_with("zzTampered"))
        .unwrap();
    assert_eq!(m.example, "unmapped-sentinel");
    assert!(
        r.missing.iter().all(|m| m.path != "zzTop"),
        "scalar top-level keys are kept as snapshot extras"
    );
}

#[test]
fn html_text_nodes_are_checked_by_element_path() {
    let mut out = Vec::new();
    walk_html(
        "<html><body><p>hello  <b>x</b></p><script>1</script></body></html>",
        &mut out,
    );
    let got: Vec<_> = out.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(got, ["html>body>p", "html>body>p>b"]);
}

#[test]
fn flags_numbers_and_empty_values_follow_the_documented_rules() {
    let idx = Index::new(vec!["public static".into(), "line 42 here".into()]);
    assert!(idx.has(&Leaf::True("isStatic".into())));
    assert!(!idx.has(&Leaf::True("isSealed".into())));
    assert!(idx.has(&Leaf::Number("42".into())));
    assert!(!idx.has(&Leaf::Number("7".into())));
    assert!(idx.has(&Leaf::Text(String::new())));
}
