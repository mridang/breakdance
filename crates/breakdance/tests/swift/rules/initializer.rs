//! The failable-initializer rule: a public initializer starts to return an optional.

use crate::common::{lib_struct_with, page_findings};
use breakdance::ir::taxonomy::Code;

/// `init` with the `mark` after the keyword.
fn init(mark: &'static str) -> Vec<String> {
    let declaration = [("keyword", "init"), ("text", mark), ("text", "()")];
    lib_struct_with("init()", "Initializer", &declaration)
}

fn rows(old: &[String], new: &[String]) -> Vec<&'static str> {
    page_findings(old, new)
        .into_iter()
        .map(|f| f.rule)
        .collect()
}

#[test]
fn an_initializer_that_becomes_failable_gives_one_finding() {
    assert_eq!(rows(&init(""), &init("?")), ["INITIALIZER_MADE_FAILABLE"]);
    assert_eq!(rows(&init(""), &init("!")), ["INITIALIZER_MADE_FAILABLE"]);
}

#[test]
fn a_finding_for_a_failable_initializer_names_the_optional_result() {
    let finding = page_findings(&init(""), &init("?")).remove(0);
    assert_eq!(finding.facts.code, Code::ReturnTypeChanged);
    assert_eq!(
        finding.message,
        "The constructor init now returns W?, not W. Code that expects W fails."
    );
}

#[test]
fn an_initializer_that_stays_or_stops_being_failable_gives_no_finding() {
    assert!(rows(&init("?"), &init("?")).is_empty());
    assert!(rows(&init("?"), &init("")).is_empty());
    assert!(rows(&init("?"), &init("!")).is_empty());
    assert!(rows(&init(""), &init("")).is_empty());
}
