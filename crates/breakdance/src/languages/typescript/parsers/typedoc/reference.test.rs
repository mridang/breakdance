//! Unit tests for `reference`, kept beside the code they check.

use super::*;

fn page(summaries: &str) -> String {
    format!(r#"<html><body><div class="col-content"><dl>{summaries}</dl></div></body></html>"#)
}

#[test]
fn a_summary_with_an_arrow_and_a_link_is_a_reference() {
    let text = page(
        r#"<dt class="tsd-member-summary" id="default"><span class="tsd-member-summary-name"><svg
class="tsd-kind-icon"></svg><span>default</span><span> → </span><a
href="classes/ShortshaPlugin.html">ShortshaPlugin</a></span></dt>"#,
    );
    let found = Reference::read_all(&text);
    assert_eq!(
        found,
        vec![Reference {
            name: "default".into(),
            target: "ShortshaPlugin".into(),
        }]
    );
}

#[test]
fn a_declaration_summary_without_an_arrow_is_not_a_reference() {
    let text = page(
        r#"<dt class="tsd-member-summary" id="default"><span class="tsd-member-summary-name"><svg
class="tsd-kind-icon"></svg><a href="classes/default.html">default</a></span></dt>"#,
    );
    assert!(Reference::read_all(&text).is_empty());
}

#[test]
fn a_page_without_summaries_gives_no_references() {
    assert!(Reference::read_all(&page("")).is_empty());
}
