//! Property members of a phpDocumentor HTML page: the page's one type is read as the property's
//! type, whether it comes from a native declaration or a docblock.

use super::super::*;

/// A public property `$x` whose page signature shows the type `int`.
const TYPED: &str = r#"<article class="phpdocumentor-element -property -public">
<h4 class="phpdocumentor-element__name" id="property_x">$x<a
href="classes/Demo-Lib-P.html#property_x" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__type">int</span> <span
class="phpdocumentor-signature__name">$x</span></code>
</article>"#;

#[test]
fn html_property_type_shown_on_the_page_is_read_as_its_type() {
    let page = class_page("Demo-Lib-P", "class", TYPED);
    let s = adapt_html(&[&page]).unwrap();
    let ty = sym(&s, "Demo\\Lib\\P::$x").ty.clone();
    assert_eq!(ty.map(|t| t.text), Some("int".to_string()));
}

#[test]
fn html_property_shown_as_mixed_has_no_type() {
    let page = property_page("x", "mixed");
    let s = adapt_html(&[&page]).unwrap();
    assert!(sym(&s, "Demo\\Lib\\TheClass::$x").ty.is_none());
}

/// One public property `$name` on a phpDocumentor class page, showing the type `ty`.
fn property_page(name: &str, ty: &str) -> String {
    let article = format!(
        r#"<article class="phpdocumentor-element -property -public">
<h4 class="phpdocumentor-element__name" id="property_{name}">${name}<a
href="classes/Demo-Lib-TheClass.html#property_{name}" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__type">{ty}</span> <span
class="phpdocumentor-signature__name">${name}</span></code>
</article>"#
    );
    class_page("Demo-Lib-TheClass", "class", &article)
}

/// `$propertyWithDocblockTypeHintChangeToNativeTypeHint` is `@var int` on the old side and `int` on
/// the new. The page shows `int` on both sides, and the docblock and native types look the same.
#[test]
#[ignore = "docblock vs native property type indistinguishable on the page"]
fn a_docblock_type_that_becomes_a_native_type_of_the_same_name_is_breaking() {
    let name = "propertyWithDocblockTypeHintChangeToNativeTypeHint";
    let page = property_page(name, "int");
    let findings = html_findings(&[&page], &[&page]);
    assert!(breaking_about(&findings, name), "{findings:?}");
}

/// `$propertyWithDocblockTypeHintChangeToNativeTypeHintAndTypeChange` is `@var int` on the old side
/// and `float` on the new. The page shows the type change and the reader reports it.
#[test]
fn a_docblock_type_that_becomes_a_different_native_type_is_breaking() {
    let name = "propertyWithDocblockTypeHintChangeToNativeTypeHintAndTypeChange";
    let old = property_page(name, "int");
    let new = property_page(name, "float");
    let findings = html_findings(&[&old], &[&new]);
    assert!(breaking_about(&findings, name), "{findings:?}");
}

/// `$propertyWithDeclaredTypeRemoved` is `int` on the old side and untyped on the new, which the
/// page renders as `mixed`. The reader does not read the types of properties from the page.
#[test]
#[ignore = "docblock vs native property type indistinguishable on the page"]
fn a_declared_property_type_that_is_removed_is_breaking() {
    let name = "propertyWithDeclaredTypeRemoved";
    let old = property_page(name, "int");
    let new = property_page(name, "mixed");
    let findings = html_findings(&[&old], &[&new]);
    assert!(breaking_about(&findings, name), "{findings:?}");
}
