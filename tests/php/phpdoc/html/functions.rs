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
