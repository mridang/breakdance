//! structure.xml: type resolution, declared limits and bad input.

use super::*;

#[test]
fn types_are_resolved_against_the_package() {
    let s = snap();
    let sig = sym(&s, "N1\\C::make()").signature.clone().unwrap();
    let ret = sig.returns.unwrap();
    assert_eq!(ret.args.len(), 2);
    assert_eq!(ret.args[0].origin, Origin::Internal);
    assert_eq!(ret.args[0].target.as_deref(), Some("N1\\C"));
    assert_eq!(sig.throws[0].origin, Origin::Builtin);
}

#[test]
fn the_snapshot_says_what_the_xml_cannot_hold() {
    let s = snap();
    assert_eq!(s.source.tool, "phpDocumentor");
    assert!(
        s.unresolved
            .iter()
            .any(|u| u.reason.contains("no native types"))
    );
}

#[test]
fn a_duplicate_declaration_is_reported_and_the_first_kept() {
    let xml = FIXTURE.replace(
        "<full_name>\\N4\\C</full_name>",
        "<full_name>\\N1\\C</full_name>",
    );
    let s = adapt_xml(&xml).unwrap();
    assert_eq!(s.symbols.iter().filter(|x| x.id == "N1\\C").count(), 1);
    assert!(
        s.unresolved
            .iter()
            .any(|u| u.symbol.as_deref() == Some("N1\\C"))
    );
}

#[test]
fn other_xml_and_broken_xml_error() {
    let e = adapt_xml("<?xml version=\"1.0\"?><root/>").unwrap_err();
    assert!(
        e.to_string().contains("not a phpDocumentor structure.xml"),
        "{e}"
    );
    assert!(adapt_xml("<project><file>").is_err());
    assert!(adapt_xml("<project></file>").is_err());
    assert!(adapt_xml("").is_err());
}
