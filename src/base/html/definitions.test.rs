//! Unit tests for `definitions`, kept beside the code they check.

use super::*;
use scraper::Html;

/// Reads the first `dl` of the markup as label and value-text pairs.
fn read(html: &str) -> Vec<(String, Vec<String>)> {
    let doc = Html::parse_fragment(html);
    let list = Node(doc.root_element()).first("dl").expect("a dl");
    list.definitions()
        .into_iter()
        .map(|(label, values)| (label, values.iter().map(|v| v.text()).collect()))
        .collect()
}

#[test]
fn each_term_collects_the_values_that_follow_it() {
    assert_eq!(
        read("<dl><dt>Name</dt><dd>one</dd><dd>two</dd><dt> Other  term </dt><dd>three</dd></dl>"),
        vec![
            (
                "Name".to_string(),
                vec!["one".to_string(), "two".to_string()]
            ),
            ("Other term".to_string(), vec!["three".to_string()]),
        ]
    );
}

#[test]
fn a_term_without_values_has_an_empty_list() {
    assert_eq!(
        read("<dl><dt>a</dt><dt>b</dt><dd>v</dd></dl>"),
        vec![
            ("a".to_string(), vec![]),
            ("b".to_string(), vec!["v".to_string()]),
        ]
    );
}

#[test]
fn values_before_the_first_term_are_left_out() {
    assert_eq!(
        read("<dl><dd>lost</dd><dt>k</dt><dd>v</dd></dl>"),
        vec![("k".to_string(), vec!["v".to_string()])]
    );
}

#[test]
fn a_list_with_no_terms_has_no_definitions() {
    assert!(read("<dl><dd>x</dd></dl>").is_empty());
    assert!(read("<dl></dl>").is_empty());
}
