//! Unit tests for `convert`, kept beside the code they check.

use super::*;
use crate::base::html::{Node, Page};
use crate::model::Location;

/// The class pages of the given `(title, package, signature, details)` pages.
fn pages(specs: &[(&str, &str, &str, &str)]) -> Vec<ClassPage> {
    let page = |(title, package, signature, details): &(&str, &str, &str, &str)| {
        let html = format!(
            r#"<html><head><meta name="description" content="package: {package}, class: X">
            </head><body><div class="header"><h1 title="{title}">{title}</h1></div>
            <section class="class-description"><div class="type-signature">{signature}</div>
            </section>{details}</body></html>"#
        );
        ClassPage::read(Node(Page::parse(&html).root())).expect("a class page")
    };
    specs.iter().map(page).collect()
}

/// The snapshot of the given pages, without a constants page.
fn snapshot(specs: &[(&str, &str, &str, &str)]) -> Snapshot {
    Conversion::new(&pages(specs), None).snapshot()
}

/// The package is the longest prefix the top-level types share.
#[test]
fn the_package_is_the_longest_prefix_the_top_level_types_share() {
    let name = r#"<span class="element-name">Box</span>"#;
    let pages = pages(&[
        ("Class Box", "demo.util", name, ""),
        ("Class Pair", "demo.util", name, ""),
        ("Class Box", "demo", name, ""),
    ]);
    assert_eq!(Conversion::package(&pages), "demo");
}

/// Enum constants carry their position among the enum constants of their type.
#[test]
fn an_enum_constant_carries_its_position() {
    let constant = |name: &str| {
        format!(
            r#"<section class="detail"><div class="member-signature">
            <span class="element-name">{name}</span></div></section>"#
        )
    };
    let details = format!(
        r#"<section class="constant-details">{}{}</section>"#,
        constant("RED"),
        constant("GREEN")
    );
    let name = r#"<span class="element-name">Color</span>"#;
    let snapshot = snapshot(&[("Enum Class Color", "demo", name, &details)]);
    let green = snapshot.symbols.iter().find(|s| s.id == "demo.Color#GREEN");
    let green = green.expect("the GREEN constant");
    assert_eq!(green.kind, Kind::EnumCase);
    assert_eq!(green.ext["ordinal"], 1);
    assert_eq!(green.modifiers, vec!["static", "final"]);
}

/// A static final field is listed as missing its value when the input has no constants page.
#[test]
fn a_static_final_field_is_listed_without_a_constants_page() {
    let details = r#"<section class="field-details"><section class="detail">
        <div class="member-signature"><span class="modifiers">public static final</span>
        <span class="return-type">int</span> <span class="element-name">MAX</span></div>
        </section></section>"#;
    let name = r#"<span class="element-name">Box</span>"#;
    let snapshot = snapshot(&[("Class Box", "demo", name, details)]);
    let max = snapshot.symbols.iter().find(|s| s.id == "demo.Box#MAX");
    let omits = max.expect("the MAX field").ext["html_omits"].to_string();
    assert!(omits.contains("constant_values"));
}

/// A method's id holds its erased parameter types, and a variadic last parameter is optional.
#[test]
fn a_method_id_holds_its_erased_parameter_types() {
    let details = r#"<section class="method-details"><section class="detail">
        <div class="member-signature"><span class="return-type">void</span>
        <span class="element-name">put</span><span class="parameters">(java.util.Map&lt;K, V&gt;
        m, int... rest)</span></div></section></section>"#;
    let name = r#"<span class="element-name">Box</span>"#;
    let snapshot = snapshot(&[("Class Box", "demo", name, details)]);
    let put = snapshot
        .symbols
        .iter()
        .find(|s| s.name == "put")
        .expect("put");
    assert_eq!(put.id, "demo.Box#put(java.util.Map,int[])");
    let params = &put.signature.as_ref().expect("a signature").params;
    assert_eq!(params[1].kind, ParamKind::Variadic);
    assert!(params[1].optional);
    assert_eq!(put.ext["varArgs"], true);
}

/// An external supertype is noted as unresolved, and an implicit superclass is not listed.
#[test]
fn an_external_supertype_is_noted_and_an_implicit_one_is_not_listed() {
    let signature = r#"<span class="element-name">Box</span>
        <span class="extends-implements">implements org.other.Thing</span>"#;
    let snapshot = snapshot(&[("Class Box", "demo", signature, "")]);
    let symbol = &snapshot.symbols[0];
    assert_eq!(symbol.supertypes.len(), 1);
    assert_eq!(symbol.ext["superclass"], "java.lang.Object");
    assert_eq!(snapshot.unresolved.len(), 1);
}

/// The `@Deprecated` annotation gives the deprecation its since and removal flags.
#[test]
fn the_deprecated_annotation_gives_since_and_removal() {
    let signature = r#"<span class="annotations">@java.lang.Deprecated(since="9",
        forRemoval=true)</span><span class="element-name">Box</span>"#;
    let snapshot = snapshot(&[("Class Box", "demo", signature, "")]);
    let deprecation = snapshot.symbols[0].deprecated.clone().expect("deprecated");
    assert_eq!(deprecation.since.as_deref(), Some("9"));
    assert!(deprecation.for_removal);
    assert_eq!(deprecation.message, None);
}

/// A type and its members without source links are placed in the file their package and type
/// name give, and flagged as derived.
#[test]
fn symbols_without_source_links_carry_a_derived_location() {
    let details = r#"<section class="method-details"><section class="detail">
        <div class="member-signature"><span class="element-name">run</span></div>
        </section></section>"#;
    let name = r#"<span class="element-name">Box</span>"#;
    let snapshot = snapshot(&[("Class Box", "demo.util", name, details)]);
    let derived = Some(Location {
        linked: false,
        file: "demo/util/Box.java".into(),
        line: None,
    });
    for symbol in &snapshot.symbols {
        assert_eq!(symbol.location, derived);
        assert_eq!(symbol.ext["location.derived"], true);
    }
}

/// A source link gives the symbol its line, with no derived flag.
#[test]
fn a_source_link_gives_an_exact_location() {
    let name = r#"<span class="element-name"><a
        href="../../src-html/demo/util/Box.html#line-12">Box</a></span>"#;
    let snapshot = snapshot(&[("Class Box", "demo.util", name, "")]);
    let symbol = &snapshot.symbols[0];
    let exact = Location {
        linked: false,
        file: "demo/util/Box.java".into(),
        line: Some(12),
    };
    assert_eq!(symbol.location, Some(exact));
    assert!(!symbol.ext.contains_key("location.derived"));
}
