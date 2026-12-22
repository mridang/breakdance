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
