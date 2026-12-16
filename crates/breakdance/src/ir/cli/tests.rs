use super::check::read_side;
use super::output::{finding_json, finding_text};
use super::rules::unknown_language;
use crate::ir::rule::{Finding, Origin, Precision, Severity};
use crate::ir::taxonomy::{Code, Facts};

fn finding(file: Option<&str>, line: Option<i64>) -> Finding {
    Finding {
        rule: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        symbol: "p.f".into(),
        file: file.map(str::to_string),
        line,
        side: file.map(|_| Origin::Base),
        precision: file.map(|_| Precision::own(line)),
        message: "public Function p.f was removed".into(),
        facts: Facts::new(Code::DeclarationRemoved, "function", "f"),
    }
}

#[test]
fn a_text_line_names_the_location_or_a_dash() {
    assert_eq!(
        finding_text(&finding(Some("client.go"), Some(12))),
        "breaking\tOBJECT_DECLARATION_REMOVED\tclient.go:12\tpublic Function p.f was removed"
    );
    assert_eq!(
        finding_text(&finding(None, None)),
        "breaking\tOBJECT_DECLARATION_REMOVED\t-\tpublic Function p.f was removed"
    );
}

#[test]
fn json_carries_every_documented_field() {
    let value = finding_json(&finding(Some("a.go"), None));
    for key in ["rule", "severity", "symbol", "file", "line", "message"] {
        assert!(value.get(key).is_some(), "missing {key}");
    }
    assert_eq!(value["severity"], "breaking");
    assert!(value["line"].is_null());
}

#[test]
fn json_names_the_snapshot_the_location_belongs_to() {
    let value = finding_json(&finding(Some("a.go"), Some(3)));
    assert_eq!(value["side"], "base");
    let value = finding_json(&finding(None, None));
    assert!(value["side"].is_null());
}

#[test]
fn json_names_the_precision_of_a_location_and_leaves_it_out_without_a_file() {
    let precision = |precision| Finding {
        precision: Some(precision),
        ..finding(Some("a.go"), Some(3))
    };
    for (given, word) in [
        (Precision::Exact, "exact"),
        (Precision::Enclosing, "enclosing"),
        (Precision::File, "file"),
    ] {
        assert_eq!(finding_json(&precision(given))["precision"], word);
    }
    let nowhere = Finding {
        precision: Some(Precision::Exact),
        ..finding(None, None)
    };
    assert!(finding_json(&nowhere).get("precision").is_none());
}

#[test]
fn a_reference_without_a_hash_is_refused() {
    let err = read_side("store.db").unwrap_err().to_string();
    assert!(err.contains("is not <db>#<snapshot>"), "{err}");
}

#[test]
fn an_unknown_language_lists_the_known_ones() {
    assert!(unknown_language("cobol").contains("expected one of"));
}
