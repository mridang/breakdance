//! The protocol rule: a public protocol gains a requirement, so every conformer must add it.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Kind;

const TRANSPORT: &str = "DemoLib.Transport";

#[test]
fn a_new_requirement_gives_one_finding_naming_the_protocol() {
    let old = base();
    let new = add(
        base(),
        "DemoLib.Transport.send(_:)",
        "DemoLib.Transport.close()",
        "close",
        Kind::Method,
        Some(TRANSPORT),
    );
    let finding = only(run("PROTOCOL_REQUIREMENT_ADDED", &old, &new));
    assert_eq!(finding.facts.code, Code::MemberRequirementAdded);
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "close");
    assert_eq!(finding.facts.owner.as_deref(), Some(TRANSPORT));
    assert_eq!(finding.facts.impact.as_str(), "implementers");
}

/// The protocol `P` of the module `Lib` with the requirements `names`, each documented by a page of
/// its own, and with a second page for each name in `defaulted`: the default implementation a
/// protocol extension gives it.
fn protocol_pages(names: &[&str], defaulted: &[&str]) -> Vec<String> {
    use crate::common::{docc_page, html_decl, lib_module, lib_page, tokens};
    let owner = tokens(&[("keyword", "protocol"), ("text", " "), ("identifier", "P")]);
    let declaration = |name: &str| {
        let pairs = [
            ("keyword", "func"),
            ("text", " "),
            ("identifier", name),
            ("text", "()"),
        ];
        html_decl(
            &pairs
                .iter()
                .map(|(k, t)| match *k {
                    "text" => format!("<span>{t}</span>"),
                    k => format!(r#"<span class="token-{k}">{t}</span>"#),
                })
                .collect::<String>(),
        )
    };
    let required = r#"<div class="requirement-metadata"><strong>Required</strong></div>"#;
    let mut pages = vec![lib_module(), lib_page(&["P"], "Protocol", &owner)];
    for name in names {
        let url = format!("lib/p/{name}()");
        let body = format!("{}{required}", declaration(name));
        pages.push(docc_page(
            &url,
            &["Lib", "P"],
            "Instance Method",
            &format!("{name}()"),
            "",
            &body,
        ));
    }
    for name in defaulted {
        let url = format!("lib/p/{name}()-4sa1l");
        let body = declaration(name);
        pages.push(docc_page(
            &url,
            &["Lib", "P"],
            "Instance Method",
            &format!("{name}()"),
            "",
            &body,
        ));
    }
    pages
}

fn requirement_rows(old: &[String], new: &[String]) -> Vec<(&'static str, String)> {
    let found = crate::common::page_findings(old, new);
    found.into_iter().map(|f| (f.rule, f.facts.name)).collect()
}

#[test]
fn a_new_requirement_in_a_documented_protocol_gives_one_finding() {
    let found = requirement_rows(
        &protocol_pages(&["a"], &[]),
        &protocol_pages(&["a", "added"], &[]),
    );
    assert_eq!(found, [("PROTOCOL_REQUIREMENT_ADDED", "added".to_string())]);
}

#[test]
fn a_new_requirement_with_a_default_implementation_gives_no_finding() {
    let new = protocol_pages(&["a", "added"], &["added"]);
    assert!(requirement_rows(&protocol_pages(&["a"], &[]), &new).is_empty());
}

/// The protocol `P` with `var value: Int { get }` (or `{ get set }` when `setter`), as pages.
fn property_requirement(setter: bool) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let owner = tokens(&[("keyword", "protocol"), ("text", " "), ("identifier", "P")]);
    let accessors: &[(&str, &str)] = if setter {
        &[
            ("text", " { "),
            ("keyword", "get"),
            ("text", " "),
            ("keyword", "set"),
            ("text", " }"),
        ]
    } else {
        &[("text", " { "), ("keyword", "get"), ("text", " }")]
    };
    let head = [
        ("keyword", "var"),
        ("text", " "),
        ("identifier", "value"),
        ("text", ": "),
        ("typeIdentifier", "Int"),
    ];
    vec![
        lib_module(),
        lib_page(&["P"], "Protocol", &owner),
        lib_page(
            &["P", "value"],
            "Instance Property",
            &tokens(&[&head[..], accessors].concat()),
        ),
    ]
}

#[test]
fn a_property_requirement_that_gains_a_setter_gives_one_finding() {
    let found = requirement_rows(&property_requirement(false), &property_requirement(true));
    assert_eq!(found, [("PROTOCOL_SETTER_ADDED", "value".to_string())]);
}

#[test]
fn a_property_requirement_that_loses_its_setter_is_a_read_only_change() {
    let found = requirement_rows(&property_requirement(true), &property_requirement(false));
    assert_eq!(found, [("PROPERTY_READONLY_ADDED", "value".to_string())]);
}

#[test]
fn a_property_requirement_that_keeps_its_accessors_gives_no_finding() {
    assert!(requirement_rows(&property_requirement(true), &property_requirement(true)).is_empty());
    assert!(
        requirement_rows(&property_requirement(false), &property_requirement(false)).is_empty()
    );
}

/// A structure `S` with `var value: Int { get }` or `{ get set }`: a setter added to a structure
/// property makes it more capable, not a requirement.
fn structure_property(setter: bool) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let owner = tokens(&[("keyword", "struct"), ("text", " "), ("identifier", "S")]);
    let accessors: &[(&str, &str)] = if setter {
        &[
            ("text", " { "),
            ("keyword", "get"),
            ("text", " "),
            ("keyword", "set"),
            ("text", " }"),
        ]
    } else {
        &[("text", " { "), ("keyword", "get"), ("text", " }")]
    };
    let head = [
        ("keyword", "var"),
        ("text", " "),
        ("identifier", "value"),
        ("text", ": "),
        ("typeIdentifier", "Int"),
    ];
    vec![
        lib_module(),
        lib_page(&["S"], "Structure", &owner),
        lib_page(
            &["S", "value"],
            "Instance Property",
            &tokens(&[&head[..], accessors].concat()),
        ),
    ]
}

#[test]
fn a_structure_property_that_gains_a_setter_gives_no_finding() {
    assert!(requirement_rows(&structure_property(false), &structure_property(true)).is_empty());
}

/// The protocol `P`, inheriting from `parents` (written after the colon) when there are any.
fn protocol_header(parents: &[&str]) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let list = format!(" : {}", parents.join(", "));
    let mut pairs = vec![("keyword", "protocol"), ("text", " "), ("identifier", "P")];
    if !parents.is_empty() {
        pairs.push(("text", list.as_str()));
    }
    vec![lib_module(), lib_page(&["P"], "Protocol", &tokens(&pairs))]
}

#[test]
fn a_protocol_that_loses_any_object_gives_one_finding() {
    let found =
        crate::common::page_findings(&protocol_header(&["AnyObject"]), &protocol_header(&[]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "PROTOCOL_CLASS_CONSTRAINT_CHANGED");
    assert_eq!(found[0].facts.before.as_deref(), Some("AnyObject"));
}

#[test]
fn a_protocol_that_gains_any_object_gives_one_finding() {
    let found =
        crate::common::page_findings(&protocol_header(&[]), &protocol_header(&["AnyObject"]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "PROTOCOL_CLASS_CONSTRAINT_CHANGED");
    assert_eq!(found[0].facts.after.as_deref(), Some("AnyObject"));
}

#[test]
fn a_protocol_that_keeps_or_never_had_any_object_gives_no_finding() {
    let page = crate::common::page_findings;
    assert!(
        page(
            &protocol_header(&["AnyObject"]),
            &protocol_header(&["AnyObject"])
        )
        .is_empty()
    );
    assert!(page(&protocol_header(&[]), &protocol_header(&[])).is_empty());
    assert!(
        page(
            &protocol_header(&["Sendable"]),
            &protocol_header(&["Sendable", "Equatable"])
        )
        .is_empty()
    );
}

#[test]
fn any_object_among_other_parents_is_found() {
    let found = crate::common::page_findings(
        &protocol_header(&["Sendable", "AnyObject"]),
        &protocol_header(&["Sendable"]),
    );
    assert!(
        found
            .iter()
            .any(|f| f.rule == "PROTOCOL_CLASS_CONSTRAINT_CHANGED"),
        "{found:?}"
    );
}

/// The protocol pages with the page of `name` stripped of its requirement badge: a member that a
/// protocol extension added.
fn extension_only(names: &[&str], name: &str) -> Vec<String> {
    let badge = r#"<div class="requirement-metadata"><strong>Required</strong></div>"#;
    protocol_pages(names, &[])
        .into_iter()
        .map(|page| {
            if page.contains(&format!("lib/p/{name}()")) {
                page.replace(badge, "")
            } else {
                page
            }
        })
        .collect()
}

#[test]
fn a_method_only_a_protocol_extension_adds_gives_no_finding() {
    let new = extension_only(&["a", "helper"], "helper");
    assert!(requirement_rows(&protocol_pages(&["a"], &[]), &new).is_empty());
}

#[test]
fn a_required_method_added_next_to_an_extension_method_still_gives_one_finding() {
    let new = extension_only(&["a", "helper", "added"], "helper");
    let found = requirement_rows(&protocol_pages(&["a"], &[]), &new);
    assert_eq!(found, [("PROTOCOL_REQUIREMENT_ADDED", "added".to_string())]);
}
