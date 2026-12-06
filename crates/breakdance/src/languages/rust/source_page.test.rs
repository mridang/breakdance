//! Unit tests for `source_page`, kept beside the code they check.

use super::*;

/// A source page of `src/lib.rs` in the shape rustdoc writes it, with each line given as markup.
fn page(lines: &[&str]) -> String {
    let body: String = lines
        .iter()
        .enumerate()
        .map(|(at, code)| {
            let n = at + 1;
            format!("<a href=#{n} id={n} data-nosnippet>{n}</a>{code}\n")
        })
        .collect();
    format!(
        "<!DOCTYPE html><html><head><meta name=\"description\" content=\"Source of the Rust file \
         `src/lib.rs`.\"><title>lib.rs - source</title></head><body><pre><code>{body}</code>\
         </pre></body></html>"
    )
}

#[test]
fn a_page_names_the_file_it_shows() {
    let source = SourcePage::read(&page(&["pub fn f() {}"])).unwrap();
    assert_eq!(source.file(), "src/lib.rs");
}

#[test]
fn a_page_without_a_source_description_is_not_read() {
    assert!(SourcePage::read("<html><body><p>plain</p></body></html>").is_none());
}

#[test]
fn an_item_under_a_must_use_attribute_is_marked() {
    let source = SourcePage::read(&page(&[
        "<span class=\"attr\">#[must_use]</span>",
        "<span class=\"kw\">pub fn </span>f() {}",
    ]))
    .unwrap();
    assert!(must_use(&source, 2));
}

#[test]
fn a_doc_comment_between_the_attribute_and_the_item_keeps_the_mark() {
    let source =
        SourcePage::read(&page(&["#[must_use]", "/// Documented.", "pub fn f() {}"])).unwrap();
    assert!(must_use(&source, 3));
}

#[test]
fn an_attribute_of_an_earlier_item_does_not_mark_the_next_one() {
    let source =
        SourcePage::read(&page(&["#[must_use]", "pub fn a() {}", "pub fn b() {}"])).unwrap();
    assert!(!must_use(&source, 3));
}

#[test]
fn a_must_use_message_marks_the_item_too() {
    let source = SourcePage::read(&page(&["#[must_use = \"why\"]", "pub fn f() {}"])).unwrap();
    assert!(must_use(&source, 2));
}

#[test]
fn an_item_with_no_attribute_is_not_marked() {
    let source = SourcePage::read(&page(&["#[inline]", "pub fn f() {}"])).unwrap();
    assert!(!must_use(&source, 2));
}

#[test]
fn the_attributes_above_an_item_are_listed_in_source_order() {
    let source = SourcePage::read(&page(&[
        "#[target_feature(enable = \"avx2\")]",
        "#[target_feature(enable = \"fma\")]",
        "pub unsafe fn f() {}",
    ]))
    .unwrap();
    assert_eq!(
        source.attributes_above(3),
        vec![
            "target_feature(enable = \"avx2\")".to_string(),
            "target_feature(enable = \"fma\")".to_string(),
        ]
    );
}

#[test]
fn an_escaped_quote_in_an_attribute_reads_as_a_quote() {
    let source = SourcePage::read(&page(&[
        "#[target_feature(enable=&quot;avx2&quot;)]",
        "pub unsafe fn f() {}",
    ]))
    .unwrap();
    assert_eq!(
        source.attributes_above(2),
        vec!["target_feature(enable=\"avx2\")".to_string()]
    );
}

/// Whether the item declared on `line` carries `#[must_use]`.
fn must_use(source: &SourcePage, line: u32) -> bool {
    source
        .attributes_above(line)
        .iter()
        .any(|attribute| attribute.starts_with("must_use"))
}
