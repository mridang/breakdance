use super::index::Index;
use super::leaf::{Leaf, walk_html, walk_json};
use super::*;
use crate::adapters;
use crate::adapters::InputFormat;
use crate::store::RawInput;
use crate::store::Store;
use crate::store::tests::RUST_PAGES;

fn stored(pages: &[String]) -> (Store, i64) {
    let refs: Vec<&str> = pages.iter().map(String::as_str).collect();
    let snap = adapters::adapt_with("rust", InputFormat::Html, &refs).unwrap();
    let mut store = Store::in_memory().unwrap();
    let raws: Vec<RawInput> = pages
        .iter()
        .enumerate()
        .map(|(i, text)| RawInput {
            name: format!("{i}.html"),
            bytes: text.clone().into_bytes(),
        })
        .collect();
    let id = store.put(&snap, InputFormat::Html, &raws).unwrap();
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
    let pages: Vec<String> = RUST_PAGES.iter().map(|p| p.to_string()).collect();
    let (store, id) = stored(&pages);
    let report = audit(&store, id).unwrap();
    assert!(report.examined > 0);
    let mut tampered = pages.clone();
    tampered[0] = tampered[0].replacen("</body>", "<p>zz-tampered-sentinel</p></body>", 1);
    assert_ne!(tampered[0], pages[0], "index.html has no body to tamper");
    let (store, id) = stored(&tampered);
    let r = audit(&store, id).unwrap();
    let m = r
        .missing
        .iter()
        .find(|m| m.example == "zz-tampered-sentinel")
        .unwrap();
    assert_eq!(m.path, "html>body>p");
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
