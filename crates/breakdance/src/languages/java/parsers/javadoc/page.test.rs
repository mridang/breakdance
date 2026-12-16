//! Unit tests for `page`, kept beside the code they check.

use super::*;
use crate::base::html::Page;

/// The class page of `demo.Box`, with `title` as its heading's title and `body` after its
/// class description, which holds `description`.
fn class_page(title: &str, description: &str, body: &str) -> Option<ClassPage> {
    let html = format!(
        r#"<html><head><meta name="description" content="declaration: package: demo, class: Box">
        </head><body><div class="header"><h1 title="{title}">{title}</h1></div>
        <section class="class-description">{description}</section>{body}</body></html>"#
    );
    ClassPage::read(Node(Page::parse(&html).root()))
}

/// A type signature that names the type `Box`.
const BOX: &str = r#"<div class="type-signature"><span class="modifiers">public final class</span>
    <span class="element-name">Box</span></div>"#;

/// A page without a type signature is not a class page.
#[test]
fn a_page_without_a_type_signature_reads_as_no_type() {
    let page = Page::parse("<html><body><h1>Index</h1></body></html>");
    assert!(ClassPage::read(Node(page.root())).is_none());
}

/// A class page reads its kind, its package-qualified name and its modifiers.
#[test]
fn a_class_page_reads_its_package_name_and_modifiers() {
    let page = class_page("Class Box", BOX, "").expect("a class page");
    assert_eq!(page.id(), "demo.Box");
    assert_eq!(page.kind(), "CLASS");
    assert_eq!(page.modifiers(), vec!["public", "final"]);
    assert!(page.members().is_empty());
}

/// A heading's title names the kind of the type.
#[test]
fn heading_titles_name_their_kind() {
    let kind = |title: &str| class_page(title, BOX, "").expect("a class page").kind();
    assert_eq!(kind("Interface Box"), "INTERFACE");
    assert_eq!(kind("Annotation Interface Box"), "ANNOTATION_TYPE");
    assert_eq!(kind("Enum Class Box"), "ENUM");
}

/// A method detail reads its result type and its docs.
#[test]
fn a_method_detail_reads_its_result_type_and_docs() {
    let page = class_page(
        "Class Box",
        BOX,
        r#"<section class="method-details"><section class="detail">
        <div class="member-signature"><span class="modifiers">public</span>
        <span class="return-type">int</span> <span class="element-name">size</span>
        <span class="parameters">()</span></div><div class="block">Counts the items.</div>
        <dl class="notes"><dt>Returns:</dt><dd>the  count</dd></dl></section></section>"#,
    )
    .expect("a class page");
    let [size] = page.members()[..] else {
        panic!("one method");
    };
    assert_eq!(size.kind(), "METHOD");
    assert_eq!(size.name(), "size");
    assert_eq!(size.result().as_deref(), Some("int"));
    assert_eq!(
        size.doc().comment().as_deref(),
        Some("Counts the items.\n@return the count")
    );
}

/// A deprecation label marks the docs, and the text after it is the message.
#[test]
fn a_deprecation_label_marks_the_docs_and_leaves_the_message() {
    let deprecated = r#"<div class="deprecation-block"><span class="deprecated-label">
        Deprecated.</span> use Crate instead</div>"#;
    let page = class_page("Class Box", &format!("{deprecated}{BOX}"), "").expect("a page");
    let doc = page.decl().doc();
    assert!(doc.deprecated());
    assert_eq!(doc.message(), Some("use Crate instead"));
    assert_eq!(
        doc.comment().as_deref(),
        Some("@deprecated use Crate instead")
    );
}

/// An enum extends `Enum` of itself, and an interface's methods are public, and abstract unless
/// default.
#[test]
fn an_enum_extends_enum_of_itself_and_interface_methods_are_abstract() {
    let heritage = r#"<div class="type-signature"><span class="element-name">Box</span>
        <span class="extends-implements">implements Runnable</span></div>"#;
    let page = class_page("Enum Class Box", heritage, "").expect("a class page");
    let superclass = Some("java.lang.Enum<demo.Box>".to_string());
    assert_eq!(
        page.heritage(),
        (superclass, vec!["Runnable".to_string()], vec![])
    );
    let method = r#"<section class="method-details"><section class="detail">
        <div class="member-signature"><span class="modifiers">default</span>
        <span class="element-name">run</span></div></section></section>"#;
    let page = class_page("Interface Box", BOX, method).expect("a class page");
    let modifiers = page.member_modifiers(page.members()[0]);
    assert_eq!(modifiers, vec!["public", "default"]);
}

/// A sealed class lists its superclass, its interfaces and the subtypes it permits.
#[test]
fn a_sealed_class_lists_what_it_extends_implements_and_permits() {
    let heritage = r#"<div class="type-signature"><span class="element-name">Box</span>
        <span class="extends-implements">extends Base implements A, Map&lt;K, V&gt;
        permits One, Two</span></div>"#;
    let page = class_page("Class Box", heritage, "").expect("a class page");
    let (superclass, interfaces, permits) = page.heritage();
    assert_eq!(superclass.as_deref(), Some("Base"));
    assert_eq!(interfaces, vec!["A", "Map<K,V>"]);
    assert_eq!(permits, vec!["One", "Two"]);
}

/// A type the notes name an enclosing type of is nested, and static unless it is a class.
#[test]
fn a_nested_interface_is_static() {
    let notes = r#"<dl class="notes"><dt>Enclosing class:</dt><dd>Outer</dd></dl>"#;
    let page = class_page("Interface Box", &format!("{notes}{BOX}"), "").expect("a page");
    assert!(page.nested());
    assert_eq!(
        page.modifiers(),
        vec!["public", "abstract", "static", "final"]
    );
}

/// A record's components come first, each a public member of its declared type.
#[test]
fn a_record_reads_its_components_from_the_signature() {
    let signature = r#"<div class="type-signature"><span class="element-name">Box</span>(int&nbsp;x,
        java.util.List&lt;String&gt;&nbsp;tags)</div>"#;
    let page = class_page("Record Class Box", signature, "").expect("a class page");
    let members = page.members();
    let names: Vec<&str> = members.iter().map(|m| m.name()).collect();
    assert_eq!(names, vec!["x", "tags"]);
    assert_eq!(members[1].ty().as_deref(), Some("java.util.List<String>"));
    assert_eq!(page.member_modifiers(members[0]), vec!["public"]);
    assert_eq!(page.modifiers(), vec!["final"]);
}

/// The constants page gives each constant's value with its source literal undone.
#[test]
fn the_constants_page_reads_each_value() {
    let html = r#"<html><body><section class="constants-summary"><div class="summary-table">
        <div class="table-header col-first">M</div><div class="table-header col-second">F</div>
        <div class="table-header col-last">V</div>
        <div class="col-first"><code id="demo.Box.MAX">static final long</code></div>
        <div class="col-second">MAX</div><div class="col-last"><code>10L</code></div>
        </div></section></body></html>"#;
    let page = Page::parse(html);
    let constants = Constants::read(&[Node(page.root())]).expect("a constants page");
    assert_eq!(constants.get("demo.Box.MAX"), Some("10"));
    assert!(Constants::read(&[]).is_none());
}

/// Each literal is undone by its declared type.
#[test]
fn literals_are_undone_by_their_type() {
    assert_eq!(Constants::literal("String", "\"a\\nb\""), "a\nb");
    assert_eq!(Constants::literal("float", "1.5f"), "1.5");
    assert_eq!(Constants::literal("char", "'c'"), "c");
    assert_eq!(Constants::literal("int", "7"), "7");
}

/// A source link on a name gives the line, in the file of the top-level type, and a member
/// without one takes the type's file, with no line.
#[test]
fn a_source_link_gives_the_file_of_the_top_level_type_and_the_line() {
    let linked = r#"<div class="type-signature"><span class="element-name"><a
        href="../src-html/demo/Outer.Box.html#line-6">Outer.Box</a></span></div>"#;
    let method = r#"<section class="method-details"><section class="detail">
        <div class="member-signature"><span class="element-name"><a
        href="../src-html/demo/Outer.Box.html#line-9">run</a></span></div></section>
        <section class="detail"><div class="member-signature"><span
        class="element-name">stop</span></div></section></section>"#;
    let page = class_page("Class Outer.Box", linked, method).expect("a class page");
    let at = |line| Location {
        linked: false,
        file: "demo/Outer.java".into(),
        line: Some(line),
    };
    assert_eq!(page.location(), (at(6), false));
    let [run, stop] = page.members()[..] else {
        panic!("two methods");
    };
    assert_eq!(run.name(), "run");
    assert_eq!(page.member_location(run), (at(9), false));
    let file_only = Location {
        line: None,
        ..at(6)
    };
    assert_eq!(page.member_location(stop), (file_only, false));
}

/// Without a source link, the type is placed, with no line, in the file its package and
/// top-level type name give, and the place is flagged as derived.
#[test]
fn without_a_source_link_the_file_is_derived_from_the_name() {
    let page = class_page("Class Outer.Box", BOX, "").expect("a class page");
    let derived = Location {
        linked: false,
        file: "demo/Outer.java".into(),
        line: None,
    };
    assert_eq!(page.location(), (derived, true));
}
