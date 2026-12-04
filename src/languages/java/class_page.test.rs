use super::*;
use crate::base::html::Page;

#[test]
fn a_page_without_a_type_signature_reads_as_no_type() {
    let page = Page::parse("<html><body><h1>Index</h1></body></html>");
    assert!(ClassPage::read(Node(page.root()), &Constants::default()).is_none());
}

#[test]
fn a_class_page_reads_its_package_name_and_modifiers() {
    let page = Page::parse(
        r#"<html><head><meta name="description"
        content="declaration: package: demo, class: Box"></head>
        <body><div class="header"><h1 title="Class Box">Class Box</h1></div>
        <div class="type-signature"><span class="modifiers">public final</span>
        <span class="element-name">Box</span></div></body></html>"#,
    );
    let decl = ClassPage::read(Node(page.root()), &Constants::default()).expect("a class page");
    assert_eq!(decl.qualified_name, "demo.Box");
    assert_eq!(decl.kind, TypeKind::Class);
    assert_eq!(decl.modifiers, vec![Modifier::Public, Modifier::Final]);
    assert!(decl.members.is_empty());
}

#[test]
fn a_method_detail_reads_its_result_type_and_docs() {
    let page = Page::parse(
        r#"<html><body><div class="header"><h1 title="Class Box">Class Box</h1></div>
        <div class="type-signature"><span class="element-name">Box</span></div>
        <section class="method-details"><ul><li>
        <section class="detail"><div class="member-signature">
        <span class="modifiers">public</span> <span class="return-type">int</span>
        <span class="element-name">size</span><span class="parameters">()</span>
        </div><div class="block">Counts the items.</div></section>
        </li></ul></section></body></html>"#,
    );
    let decl = ClassPage::read(Node(page.root()), &Constants::default()).expect("a class page");
    let [size] = decl.members.as_slice() else {
        panic!("one method, got {}", decl.members.len());
    };
    assert_eq!(size.kind, MemberKind::Method);
    assert_eq!(size.name, "size");
    assert_eq!(size.return_type.as_deref(), Some("int"));
    assert_eq!(size.doc.as_deref(), Some("Counts the items."));
}

#[test]
fn a_deprecation_label_marks_the_docs_and_leaves_the_message() {
    let page = Page::parse(
        r#"<html><body><div class="header"><h1 title="Class Box">Class Box</h1></div>
        <div class="type-signature"><span class="element-name">Box</span></div>
        <section class="class-description"><div class="deprecation-block"><span class="deprecated-label">Deprecated.</span>
        use Crate instead</div></section></body></html>"#,
    );
    let decl = ClassPage::read(Node(page.root()), &Constants::default()).expect("a class page");
    assert!(decl.deprecated);
    assert_eq!(decl.doc.as_deref(), Some("@deprecated use Crate instead"));
}
