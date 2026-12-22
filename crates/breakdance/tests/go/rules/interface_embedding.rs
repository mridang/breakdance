//! Findings for interfaces read from gopages pages: embedding an interface or writing out its
//! methods is the same method set, and a type implements an interface only with its signatures.

use super::gopages::{messages, method, reported, silent, ty};

/// The interfaces `Reader`, `Writer` and `Closer` of the package.
fn parts() -> String {
    ty("Reader", "type Reader interface {\n\tRead()\n}")
        + &ty("Writer", "type Writer interface {\n\tWrite()\n}")
        + &ty("Closer", "type Closer interface {\n\tClose()\n}")
}

/// The interface `name` with the given lines, after the parts.
fn with(name: &str, lines: &[&str]) -> String {
    parts()
        + &ty(
            name,
            &format!("type {name} interface {{\n\t{}\n}}", lines.join("\n\t")),
        )
}

#[test]
fn writing_out_the_methods_of_an_embedded_interface_is_not_reported() {
    silent(
        &with("RW", &["Reader", "Writer"]),
        &with("RW", &["Read()", "Write()"]),
    );
}

#[test]
fn embedding_the_interfaces_that_have_the_methods_is_not_reported() {
    silent(
        &with("Expanded", &["Read()", "Close()"]),
        &with("Expanded", &["Reader", "Closer"]),
    );
}

#[test]
fn an_interface_that_loses_a_method_with_its_embedded_interface_is_reported() {
    reported(
        &with("RW", &["Reader", "Writer"]),
        &with("RW", &["Reader"]),
        "no longer extends",
    );
    reported(
        &with("RW", &["Reader", "Writer"]),
        &with("RW", &["Read()"]),
        "no longer extends",
    );
}

#[test]
fn an_interface_that_loses_a_method_it_wrote_out_is_reported() {
    reported(
        &with("Expanded", &["Read()", "Close()"]),
        &with("Expanded", &["Reader"]),
        "Close was removed",
    );
}

#[test]
fn an_embedded_interface_that_is_not_on_the_pages_is_still_reported_when_replaced() {
    let embeds = |name: &str| ty("RW", &format!("type RW interface {{\n\t{name}\n}}"));
    reported(
        &embeds("io.Reader"),
        &embeds("io.Writer"),
        "no longer extends",
    );
}

/// The interfaces `Sv` and `Open`, and a struct whose method `Do` is the one given.
fn service(do_method: Option<&str>) -> String {
    let inner = ty("Inner", "type Inner struct{}")
        + &do_method
            .map(|decl| method("Inner", "Do", decl))
            .unwrap_or_default();
    ty("Sv", "type Sv interface {\n\tDo(a int)\n}")
        + &ty("Open", "type Open interface {\n\tDo()\n}")
        + &inner
}

#[test]
fn a_struct_that_loses_a_method_is_not_reported_for_an_interface_it_never_implemented() {
    let found = messages(&service(Some("func (i Inner) Do()")), &service(None));
    let rows = found.join("\n");
    assert!(rows.contains("Do was removed"), "{rows}");
    assert!(rows.contains("Open"), "{rows}");
    assert!(!rows.contains("Sv"), "{rows}");
}

#[test]
fn a_struct_that_loses_a_method_with_the_signature_of_an_interface_is_reported() {
    let found = messages(&service(Some("func (i Inner) Do(a int)")), &service(None));
    let rows = found.join("\n");
    assert!(rows.contains("Sv"), "{rows}");
    assert!(!rows.contains("Open"), "{rows}");
}
