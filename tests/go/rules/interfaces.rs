//! Interface rule: a type that drops a method of a public interface stops implementing it.

use super::*;

#[test]
fn a_type_that_drops_an_interface_method_is_flagged() {
    let interface = |methods: &[&str]| {
        let mut out = vec![make_symbol(
            "example.com/lib.I",
            Kind::Interface,
            Some("example.com/lib"),
        )];
        for m in methods {
            out.push(make_symbol(
                &format!("example.com/lib.I.{m}"),
                Kind::Method,
                Some("example.com/lib.I"),
            ));
        }
        out
    };
    let concrete = |methods: &[&str]| {
        let mut out = vec![make_symbol(
            "example.com/lib.T",
            Kind::Struct,
            Some("example.com/lib"),
        )];
        for m in methods {
            out.push(make_symbol(
                &format!("example.com/lib.T.{m}"),
                Kind::Method,
                Some("example.com/lib.T"),
            ));
        }
        out
    };
    let mut old_symbols = interface(&["M"]);
    old_symbols.extend(concrete(&["M"]));
    let mut new_symbols = interface(&["M"]);
    new_symbols.extend(concrete(&[]));
    let findings = run(
        "INTERFACE_NO_LONGER_IMPLEMENTS",
        &make_snapshot(old_symbols),
        &make_snapshot(new_symbols),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "example.com/lib.T");
    assert_eq!(
        findings[0].message,
        "public example.com/lib.T no longer implements example.com/lib.I"
    );
}
