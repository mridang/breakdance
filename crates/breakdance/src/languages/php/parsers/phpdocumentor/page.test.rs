use super::*;

/// A class page of `Demo\Lib\C` holding the given labels and members.
fn page(labels: &str, members: &str) -> Page {
    Page::read(&format!(
        r#"<html><body><article class="phpdocumentor-element -class">{labels}
<p class="phpdocumentor-summary">The class.</p>
<a href="classes/.html" class="headerlink"></a>
<a href="classes/Demo-Lib-C.html#toc" class="headerlink"></a></article>{members}</body></html>"#
    ))
}

/// A method article with the given signature body.
fn method(signature: &str) -> String {
    format!(
        r#"<article class="phpdocumentor-element -method -protected deprecated">
<h4 class="phpdocumentor-element__name">m()</h4>
<code class="phpdocumentor-code phpdocumentor-signature">{signature}</code></article>"#
    )
}

#[test]
fn the_class_is_named_by_its_first_classes_link_with_a_stem() {
    let page = page("", "");
    assert_eq!(page.kind(), Some("class"));
    assert_eq!(page.name().as_deref(), Some("Demo\\Lib\\C"));
    assert_eq!(page.summary(), Some("The class."));
}

#[test]
fn labels_before_the_first_member_mark_the_class() {
    let labels = r#"<div class="phpdocumentor-label">Final <span>Yes</span></div>"#;
    let member = r#"<article class="phpdocumentor-element -method">
<div class="phpdocumentor-label">Abstract Yes</div></article>"#;
    let page = page(labels, member);
    assert!(page.labelled("final"));
    assert!(!page.labelled("abstract"));
}

#[test]
fn a_signature_gives_its_words_types_and_arguments() {
    let signature = r#"<span>protected static</span> <span
class="phpdocumentor-signature__name">m</span>(<span
class="phpdocumentor-signature__argument">[<span class="phpdocumentor-signature__argument__type">? <abbr title="\N\T">T</abbr> | \Q</span>
&amp;<span class="phpdocumentor-signature__argument__name">$x</span> = 5 ]</span>)"#;
    let page = page("", &method(signature));
    let member = page.members()[0];
    assert_eq!(member.name(), Some("m"));
    assert!(member.has_word("static") && member.deprecated());
    assert_eq!(member.visibility(), "protected");
    let argument = member.arguments()[0];
    assert_eq!(argument.name(), "x");
    assert_eq!(argument.ty(), Some("?N\\T|Q"));
    assert_eq!(argument.default().as_deref(), Some("5"));
    assert!(argument.optional() && argument.shows("&") && !argument.shows("..."));
}

#[test]
fn a_page_without_a_class_file_or_function_describes_no_code() {
    let page = Page::read("<html><body><p>x</p></body></html>");
    assert!(!page.describes_code());
}

#[test]
fn a_file_page_with_no_function_still_describes_code() {
    let page = Page::read(r#"<article class="phpdocumentor-element -file"></article>"#);
    assert!(page.describes_code());
}

#[test]
fn a_function_is_named_with_the_namespace_its_link_gives() {
    let page = Page::read(
        r#"<article class="phpdocumentor-element -function"><h4
class="phpdocumentor-element__name">f()<a href="namespaces/demo-lib.html#f" class="headerlink"
></a></h4><code class="phpdocumentor-signature"><span
class="phpdocumentor-signature__name">f</span></code></article>"#,
    );
    assert_eq!(
        page.functions()[0].qualified().as_deref(),
        Some("demo\\lib\\f")
    );
}

#[test]
fn the_header_lists_extends_and_implements_names_without_the_backslash() {
    let header = r#"<h2><span class="phpdocumentor-element__extends">extends
<a href="classes/B.html"><abbr title="\Demo\B">B</abbr></a></span>
<span class="phpdocumentor-element__implements">implements
<a href="classes/IA.html"><abbr title="\IA">IA</abbr></a>, <a href="classes/IE.html"><abbr
title="\IE">IE</abbr></a></span></h2>"#;
    let page = Page::read(&format!(
        r#"<html><body><article class="phpdocumentor-element -class">{header}
<a href="classes/Demo-C.html" class="headerlink"></a></article></body></html>"#
    ));
    assert_eq!(
        page.supertypes(),
        vec![
            ("extends", "Demo\\B".to_string()),
            ("implements", "IA".to_string()),
            ("implements", "IE".to_string()),
        ]
    );
}

#[test]
fn a_page_without_a_header_relation_has_no_supertypes() {
    assert!(page("", "").supertypes().is_empty());
}

#[test]
fn a_reference_operator_before_the_name_marks_a_by_reference_return() {
    let by_ref = r#"<span class="phpdocumentor-signature__reference-operator">&amp;</span>
<span class="phpdocumentor-signature__name">m</span>()"#;
    let marked = page("", &method(by_ref));
    assert!(marked.members()[0].returns_by_ref());
    let by_value = r#"<span class="phpdocumentor-signature__name">m</span>()"#;
    let plain = page("", &method(by_value));
    assert!(!plain.members()[0].returns_by_ref());
}

#[test]
fn a_docblock_tag_of_an_article_is_read_by_name() {
    let tags = r#"<dl class="phpdocumentor-tag-list"><dt><span class="phpdocumentor-tag__name">no-named-arguments</span></dt></dl>"#;
    let page = page("", &method(&format!("<span>m</span>{tags}")));
    assert!(page.members()[0].has_tag("no-named-arguments"));
    assert!(!page.members()[0].has_tag("internal"));
}

#[test]
fn a_read_only_modifier_in_the_heading_marks_a_readonly_property() {
    let heading = r#"<span class="phpdocumentor-element__modifiers"><small
class="phpdocumentor-element__modifier">read-only</small></span>"#;
    let member = format!(
        r#"<article class="phpdocumentor-element -property"><h4 class="phpdocumentor-element__name">$p {heading}</h4></article>"#
    );
    let page = page("", &member);
    assert!(page.members()[0].has_modifier("read-only"));
    assert!(!page.members()[0].has_modifier("abstract"));
}

#[test]
fn an_enum_case_article_is_a_constant_member() {
    let case = r#"<article class="phpdocumentor-element -enum-case"><h4 class="phpdocumentor-element__name" id="enumcase_March">March</h4></article>"#;
    let page = page("", case);
    assert_eq!(page.members()[0].member_kind(), Some("constant"));
    assert_eq!(page.members()[0].name(), Some("March"));
}

/// A class-like page as phpDocumentor 3.10 writes it: the article of an enum is `-class`, and the
/// backing type follows the name in the `extends` span.
fn class_page(header: &str, cases: &str) -> Page {
    Page::read(&format!(
        r#"<html><body><article class="phpdocumentor-element -class">
<h2 class="phpdocumentor-content__title">Level {header}</h2>
<a href="classes/Level.html" class="headerlink"></a></article>{cases}</body></html>"#
    ))
}

#[test]
fn a_class_page_with_a_backing_type_in_its_header_is_a_backed_enum() {
    let page = class_page(
        r#"<span class="phpdocumentor-element__extends">
        : int
    </span>"#,
        "",
    );
    assert_eq!(page.kind(), Some("enum"));
    assert_eq!(page.backing_type(), Some("int"));
}

#[test]
fn a_class_page_that_lists_enum_cases_is_an_enum_without_a_backing_type() {
    let case = r#"<article class="phpdocumentor-element -enum-case"><h4 class="phpdocumentor-element__name" id="enumcase_Low">Low</h4></article>"#;
    let page = class_page("", case);
    assert_eq!(page.kind(), Some("enum"));
    assert_eq!(page.backing_type(), None);
}

#[test]
fn a_class_page_that_extends_a_parent_is_not_an_enum() {
    let page = class_page(
        r#"<span class="phpdocumentor-element__extends">extends
<a href="classes/B.html"><abbr title="\B">B</abbr></a></span>"#,
        "",
    );
    assert_eq!(page.kind(), Some("class"));
    assert_eq!(page.backing_type(), None);
}
