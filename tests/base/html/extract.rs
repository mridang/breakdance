//! Checks that Page::extract reads one entry per match and handles missing attributes and bad
//! selectors.

use crate::common::PAGE;
use super_ast::base::html::{Extract, Page, Source};

#[test]
fn extract_reads_one_entry_per_match_through_its_build_function() {
    let page = Page::parse(PAGE);
    let read = |h: scraper::ElementRef<'_>| {
        (
            Source::Attr("id").read(h),
            Source::Attr("data-kind").read(h),
            Source::Text.read(h),
        )
    };
    let extract = Extract {
        entries: "h3[data-kind]",
        build: &read,
    };
    let entries = page.extract(&extract).unwrap();
    assert_eq!(
        entries,
        vec![
            ("A".into(), "function".into(), "func A".into()),
            ("B".into(), "type".into(), "type B".into()),
        ]
    );
}

#[test]
fn a_missing_attribute_reads_as_empty_and_an_invalid_selector_errors() {
    let page = Page::parse(PAGE);
    let read = |p: scraper::ElementRef<'_>| Source::Attr("href").read(p);
    let extract = Extract {
        entries: "p.note",
        build: &read,
    };
    assert_eq!(page.extract(&extract).unwrap(), vec![String::new()]);
    let broken = Extract {
        entries: "h3[",
        build: &read,
    };
    assert!(page.extract(&broken).is_err());
}
