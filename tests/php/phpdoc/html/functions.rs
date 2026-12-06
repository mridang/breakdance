//! Namespace-level functions of a phpDocumentor file page: each takes its namespace from its link.

use super::super::*;

/// A file page with `changed()` in the global namespace (returns string) and in `N1` (returns int).
const FILE: &str = r#"<html><body>
<article class="phpdocumentor-element -file"><h2>Test.php</h2></article>
<article class="phpdocumentor-element -function - ">
<h4 class="phpdocumentor-element__name" id="function_changed">changed()<a
href="namespaces/default.html#function_changed" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span class="phpdocumentor-signature__name"
>changed</span><span>(</span><span>)</span><span> : </span><span
class="phpdocumentor-signature__response_type">string</span></code>
</article>
<article class="phpdocumentor-element -function - ">
<h4 class="phpdocumentor-element__name" id="function_changed">changed()<a
href="namespaces/n1.html#function_changed" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span class="phpdocumentor-signature__name"
>changed</span><span>(</span><span>)</span><span> : </span><span
class="phpdocumentor-signature__response_type">int</span></code>
</article>
</body></html>"#;

#[test]
fn html_functions_of_one_short_name_keep_their_namespaces() {
    let s = adapt_html(&[FILE]).unwrap();
    let global = sym(&s, "changed()");
    let n1 = sym(&s, "n1\\changed()");
    assert_eq!(
        global
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "string"
    );
    assert_eq!(
        n1.signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "int"
    );
}

/// One phpDocumentor file page with the namespace function `name()` in `TheNamespace`, returning
/// `mixed`. The benchmark renders the same page for both sides of a `#[\NoDiscard]` change.
fn nodiscard_page(name: &str) -> String {
    format!(
        r#"<html><body>
<article class="phpdocumentor-element -file"><h2>Test.php</h2></article>
<article class="phpdocumentor-element -function - ">
<h4 class="phpdocumentor-element__name" id="function_{name}">{name}()<a
href="namespaces/thenamespace.html#function_{name}" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature "><span
class="phpdocumentor-signature__name">{name}</span><span>(</span><span>)</span><span> : </span><span
class="phpdocumentor-signature__response_type">mixed</span></code>
</article>
</body></html>"#
    )
}

/// `becameNoDiscard()` gains `#[\NoDiscard]` on the new side. The page does not show the
/// attribute, so both sides read the same and no finding can be made.
#[test]
#[ignore = "phpDocumentor does not render #[\\NoDiscard]"]
fn a_function_that_gains_nodiscard_is_breaking() {
    let page = nodiscard_page("becameNoDiscard");
    let findings = html_findings(&[&page], &[&page]);
    assert!(breaking_about(&findings, "becameNoDiscard"), "{findings:?}");
}

/// `becameNoDiscardWithDifferentCasing()` gains `#[\nodiscard]`, which PHP reads as the same
/// attribute. The page does not show it, so the two sides read the same.
#[test]
#[ignore = "phpDocumentor does not render #[\\NoDiscard]"]
fn a_function_that_gains_nodiscard_in_other_casing_is_breaking() {
    let page = nodiscard_page("becameNoDiscardWithDifferentCasing");
    let findings = html_findings(&[&page], &[&page]);
    assert!(
        breaking_about(&findings, "becameNoDiscardWithDifferentCasing"),
        "{findings:?}"
    );
}

/// `becameNoDiscardViaImport()` gains `#[ImportedNoDiscard]`, an alias of `NoDiscard`. The page
/// does not show the attribute, so the two sides read the same.
#[test]
#[ignore = "phpDocumentor does not render #[\\NoDiscard]"]
fn a_function_that_gains_nodiscard_through_an_import_is_breaking() {
    let page = nodiscard_page("becameNoDiscardViaImport");
    let findings = html_findings(&[&page], &[&page]);
    assert!(
        breaking_about(&findings, "becameNoDiscardViaImport"),
        "{findings:?}"
    );
}
