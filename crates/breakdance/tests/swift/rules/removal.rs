//! Removal tests for the Swift adapter: a member or a type that a non-vended target no longer
//! declares is not a breaking change for any consumer.

use crate::common::{html_findings, json_findings};
use breakdance::ir::rule::Severity;

/// A DocC page of the target `Qux`: one breadcrumb per `hrefs` entry, the eyebrow, the title and
/// the declaration `body`.
fn qux_page(url: &str, hrefs: &[&str], eyebrow: &str, title: &str, body: &str) -> String {
    let crumbs: String = hrefs
        .iter()
        .map(|href| {
            format!(
                r#"<li class="nav-menu-item hierarchy-item"><a class="parent item"
href="{href}">Qux</a></li>"#
            )
        })
        .collect();
    format!(
        r#"<html><head><meta property="og:url"
content="https://docs.example/documentation/{url}"></head><body><main>
<ul class="nav-menu-items hierarchy">{crumbs}</ul>
<div class="topictitle"><span class="eyebrow">{eyebrow}</span><h1
class="title"><span>{title}</span></h1></div>
{body}
</main></body></html>"#
    )
}

/// The module page of the target `Qux`, identical on both sides.
fn qux_module() -> String {
    r#"<html><head><meta property="og:url"
content="https://docs.example/documentation/qux/"></head><body><main>
<div class="topictitle"><span class="eyebrow">Framework</span><h1
class="title"><span>Qux</span></h1></div>
</main></body></html>"#
        .to_string()
}

/// The declaration `class Qux<...>` with the type parameters `params`, as the DocC page renders it.
fn class_declaration(params: &[&str]) -> String {
    let names: Vec<String> = params
        .iter()
        .map(|p| format!(r#"<span class="token-genericParameter">{p}</span>"#))
        .collect();
    let generics = names.join("<span>,</span>");
    format!(
        r#"<section class="declaration"><pre class="source"><code><span
class="token-keyword">class</span> <span class="token-identifier">Qux</span>
<span>&lt;</span>{generics}<span>&gt;</span></code></pre></section>"#
    )
}

/// The class `Qux<T>` on the old side, under the module `Qux`.
fn qux_class_old() -> String {
    qux_page(
        "qux/qux/",
        &["/documentation/qux"],
        "Class",
        "Qux",
        &class_declaration(&["T"]),
    )
}

/// The class `Qux<T, U>` on the new side: the type parameter list changed.
fn qux_class_new() -> String {
    qux_page(
        "qux/qux/",
        &["/documentation/qux"],
        "Class",
        "Qux",
        &class_declaration(&["T", "U"]),
    )
}

/// The instance property `x` of `Qux`, which only the old side documents: the new side makes it
/// private, so its page is gone.
fn qux_x_old() -> String {
    let declaration = r#"<section class="declaration"><pre class="source"><code><span
class="token-keyword">let</span> <span class="token-identifier">x</span><span>: </span><span
class="type-identifier-link"><span>Int</span></span></code></pre></section>"#;
    qux_page(
        "qux/qux/x/",
        &["/documentation/qux", "/documentation/qux/qux"],
        "Instance Property",
        "x",
        declaration,
    )
}

/// Benchmark case `spm06_nonvended_target`: `Qux` is an executable target that no library vends,
/// so the changes to it are compatible. The pages show the removal of `x` and the type parameter
/// change, and the only fact that says `Qux` is not vended is in `Package.swift`.
#[test]
#[ignore = "IMPOSSIBLE_HTML: product membership is only in Package.swift, not on any page"]
fn changes_to_a_target_no_product_vends_are_not_breaking() {
    let module = qux_module();
    let (old_class, old_x) = (qux_class_old(), qux_x_old());
    let new_class = qux_class_new();
    let findings = html_findings(&[&module, &old_class, &old_x], &[&module, &new_class]);
    assert!(
        findings.iter().all(|f| f.severity != Severity::Breaking),
        "{findings:?}"
    );
}

const MODULE: &str = include_str!("../../fixtures/swift/samples/docc_archive/operator/module.json");
const TYPE: &str = include_str!("../../fixtures/swift/samples/docc_archive/operator/type.json");
const OVERLOAD: &str =
    include_str!("../../fixtures/swift/samples/docc_archive/operator/overload.json");
const INHERITED: &str =
    include_str!("../../fixtures/swift/samples/docc_archive/operator/inherited.json");

#[test]
fn removing_an_operator_overload_that_the_protocol_also_requires_is_one_removal() {
    let findings = json_findings(
        &[MODULE, TYPE, OVERLOAD, INHERITED],
        &[MODULE, TYPE, INHERITED],
    );
    let rows: Vec<(&str, &str)> = findings
        .iter()
        .map(|f| (f.rule, f.facts.name.as_str()))
        .collect();
    assert_eq!(rows, [("OBJECT_DECLARATION_REMOVED", ">=")]);
}

#[test]
fn keeping_an_operator_overload_next_to_the_inherited_one_is_no_change() {
    let both = [MODULE, TYPE, OVERLOAD, INHERITED];
    assert!(json_findings(&both, &both).is_empty());
}

#[test]
fn a_removed_operator_overload_is_placed_at_its_old_declaration() {
    let overload = OVERLOAD.replacen(
        r#""externalID""#,
        r#""remoteSource":{"fileName":"V.swift","url":"https://github.com/o/r/blob/abc/Sources/Lib/V.swift#L7"},"externalID""#,
        1,
    );
    let declared_type = TYPE.replacen(
        r#""externalID""#,
        r#""remoteSource":{"fileName":"V.swift","url":"https://github.com/o/r/blob/abc/Sources/Lib/V.swift#L1"},"externalID""#,
        1,
    );
    let findings = json_findings(
        &[MODULE, &declared_type, &overload, INHERITED],
        &[MODULE, &declared_type, INHERITED],
    );
    let places: Vec<_> = findings
        .iter()
        .map(|f| (f.file.as_deref(), f.line, f.side.map(|s| s.as_str())))
        .collect();
    assert_eq!(
        places,
        [(Some("Sources/Lib/V.swift"), Some(7), Some("base"))]
    );
}

const EQUATABLE_MODULE: &str =
    include_str!("../../fixtures/swift/samples/docc_archive/equatable/old/lib.json");
const EQUATABLE_OLD: &str =
    include_str!("../../fixtures/swift/samples/docc_archive/equatable/old/outcome.json");
const EQUATABLE_NOT_EQUAL: &str =
    include_str!("../../fixtures/swift/samples/docc_archive/equatable/old/not_equal.json");
const EQUATABLE_NEW: &str =
    include_str!("../../fixtures/swift/samples/docc_archive/equatable/new/outcome.json");

#[test]
fn a_type_that_stops_being_equatable_loses_no_member_of_its_own() {
    let findings = json_findings(
        &[EQUATABLE_MODULE, EQUATABLE_OLD, EQUATABLE_NOT_EQUAL],
        &[EQUATABLE_MODULE, EQUATABLE_NEW],
    );
    let rows: Vec<(&str, &str)> = findings
        .iter()
        .map(|f| (f.rule, f.facts.name.as_str()))
        .collect();
    assert_eq!(rows, [("TYPE_SUPERTYPE_REMOVED", "Outcome")]);
}

#[test]
fn a_removed_type_does_not_also_report_the_member_it_only_inherited() {
    let findings = json_findings(
        &[EQUATABLE_MODULE, EQUATABLE_OLD, EQUATABLE_NOT_EQUAL],
        &[EQUATABLE_MODULE],
    );
    let names: Vec<&str> = findings.iter().map(|f| f.facts.name.as_str()).collect();
    assert_eq!(names, ["Outcome"]);
}
