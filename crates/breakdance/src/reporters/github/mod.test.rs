use super::*;
use crate::reporters::tests::{Capture, Fixture};

#[test]
fn a_breaking_finding_with_a_location_is_an_error_annotation() {
    let report = Report::ir(vec![Fixture::breaking(Some("client.go"), Some(12))]);
    assert_eq!(
        Capture::render(&Github, &report),
        "::error file=client.go,line=12,title=declaration.removed f::public Function p.f was \
        removed\n"
    );
}

#[test]
fn a_review_finding_without_a_location_is_a_warning_with_only_a_title() {
    let report = Report::ir(vec![Fixture::review()]);
    assert_eq!(
        Capture::render(&Github, &report),
        "::warning title=declaration.removed f::public Function p.g changed its parameters\n"
    );
}

#[test]
fn a_leak_is_an_error_annotation_without_a_file() {
    let report = Report::check(vec![("a.json".to_string(), vec![Fixture::internal_leak()])]);
    assert_eq!(
        Capture::render(&Github, &report),
        "::error title=internal.exposed peek::The public method peek exposes the internal type \
        demo.lib.Internals. Users cannot rely on it. Path: demo.lib.Client#peek() -> \
        demo.lib.Internals\n"
    );
}

#[test]
fn a_line_without_a_file_is_left_out() {
    let report = Report::ir(vec![Fixture::breaking(None, Some(7))]);
    assert_eq!(
        Capture::render(&Github, &report),
        "::error title=declaration.removed f::public Function p.f was removed\n"
    );
}

#[test]
fn messages_escape_percent_and_line_breaks() {
    let issue = Issue {
        rule: "rule".into(),
        level: Level::Error,
        message: "100% done\r\nnext".into(),
        symbol: "s".into(),
        file: None,
        line: None,
        side: None,
        facts: None,
    };
    assert_eq!(
        Annotation(&issue).to_string(),
        "::error title=rule::100%25 done%0D%0Anext"
    );
}

#[test]
fn properties_also_escape_colons_and_commas() {
    let issue = Issue {
        rule: "a:b,c".into(),
        level: Level::Warning,
        message: "m".into(),
        symbol: "s".into(),
        file: Some("dir,x:y.go".into()),
        line: Some(3),
        side: None,
        facts: None,
    };
    assert_eq!(
        Annotation(&issue).to_string(),
        "::warning file=dir%2Cx%3Ay.go,line=3,title=a%3Ab%2Cc::m"
    );
}

#[test]
fn a_note_is_a_warning_annotation() {
    let issue = Issue {
        rule: "r".into(),
        level: Level::Note,
        message: "m".into(),
        symbol: "s".into(),
        file: None,
        line: None,
        side: None,
        facts: None,
    };
    assert_eq!(Annotation(&issue).to_string(), "::warning title=r::m");
}

#[test]
fn a_file_without_a_line_is_annotated_on_the_file_only() {
    let report = Report::ir(vec![Fixture::breaking(Some("client.go"), None)]);
    assert_eq!(
        Capture::render(&Github, &report),
        "::error file=client.go,title=declaration.removed f::public Function p.f was \
        removed\n"
    );
}

#[test]
fn a_located_leak_is_annotated_at_its_file_and_line() {
    let report = Report::check(vec![(
        "a.json".to_string(),
        vec![Fixture::located_leak("lib/client.go", Some(4))],
    )]);
    assert!(
        Capture::render(&Github, &report)
            .starts_with("::error file=lib/client.go,line=4,title=internal.exposed peek::")
    );
}
