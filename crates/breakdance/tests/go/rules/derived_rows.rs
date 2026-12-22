//! Findings read from gopages pages that say one change once: a removed embedded field, and an
//! interface that gained a method while a type it never touched did not change.

use super::gopages::{findings, messages, method, reported, ty};

/// The struct `Wrap` with the given body, and the types it can embed.
fn wrap(body: &str) -> String {
    ty("Base", "type Base struct{}")
        + &ty("Iface", "type Iface interface {\n\tDo()\n}")
        + &ty("Wrap", &format!("type Wrap struct {{\n{body}}}"))
}

#[test]
fn a_removed_embedded_struct_is_reported_once() {
    let found = messages(&wrap("\tBase\n"), &wrap(""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("field Base was removed"), "{found:?}");
}

#[test]
fn a_removed_embedded_pointer_and_interface_are_reported_once() {
    let pointer = messages(&wrap("\t*Base\n"), &wrap(""));
    assert_eq!(pointer.len(), 1, "{pointer:?}");
    let interface = messages(&wrap("\tIface\n"), &wrap(""));
    assert_eq!(interface.len(), 1, "{interface:?}");
    assert!(interface[0].contains("field Iface"), "{interface:?}");
}

#[test]
fn an_embedded_field_that_is_kept_is_not_reported() {
    let found = messages(&wrap("\tBase\n"), &wrap("\tBase\n"));
    assert!(found.is_empty(), "{found:?}");
}

/// The interface `Open` with the given methods, the struct `Rm` with the given methods, and the
/// struct `Other` that has no method.
fn open(interface: &[&str], methods: &[&str]) -> String {
    let lines: Vec<String> = interface.iter().map(|name| format!("\t{name}()")).collect();
    let calls: String = methods
        .iter()
        .map(|name| method("Rm", name, &format!("func (Rm) {name}()")))
        .collect();
    ty(
        "Open",
        &format!("type Open interface {{\n{}\n}}", lines.join("\n")),
    ) + &ty("Rm", "type Rm struct{}")
        + &ty("Other", "type Other struct{}")
        + &calls
}

#[test]
fn an_interface_that_gains_a_method_does_not_remove_the_parent_of_an_untouched_type() {
    let found = messages(&open(&["Do"], &["Do"]), &open(&["Do", "Added"], &["Do"]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("Open now requires the method Added"),
        "{found:?}"
    );
}

#[test]
fn a_type_that_lost_its_method_still_no_longer_implements_the_interface() {
    reported(
        &open(&["Do"], &["Do"]),
        &open(&["Do"], &[]),
        "Rm no longer extends or implements",
    );
}

#[test]
fn a_type_that_lost_a_method_while_the_interface_gained_one_is_still_reported() {
    let found = findings(&open(&["Do"], &["Do"]), &open(&["Do", "Added"], &[]));
    let words: Vec<&str> = found.iter().map(|f| f.message.as_str()).collect();
    assert!(
        words
            .iter()
            .any(|m| m.contains("Rm no longer extends or implements")),
        "{words:?}"
    );
    assert!(
        words
            .iter()
            .any(|m| m.contains("now requires the method Added")),
        "{words:?}"
    );
}
