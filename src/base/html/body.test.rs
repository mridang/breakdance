//! Unit tests for `body`, kept beside the private code they check.

use super::*;
use crate::base::html::{Layout, Page};

const LAYOUT: Layout = Layout {
    object: "div.doc-object",
    kinds: &[("doc-module", "module"), ("doc-class", "class")],
    anchors: &[("module", "a[id]")],
    heading: "h1, h2, h3",
    signature: "code",
    labels: "small.label",
    contents: "doc-contents",
    docs_skip: ".doc-children, .doc-class-bases, table, :has(.doc-section-title)",
    bases: "p.doc-class-bases code",
    nests_in: &["module", "class"],
};

const NESTED: &str = r#"<div class="doc-object doc-class"><h2 id="pkg.A"><code>class A</code></h2>
<div class="doc-contents"><p class="doc-class-bases"><code>Base</code></p>
<div class="doc-object doc-class"><h3 id="pkg.A.B"><code>B</code></h3>
<div class="doc-contents"><p class="doc-class-bases"><code>Inner</code></p></div></div>
</div></div>"#;

#[test]
fn bases_skip_those_of_a_nested_object() {
    let page = Page::parse(NESTED);
    let q = Queries::new(LAYOUT).unwrap();
    let outer = q.child_objects(page.root())[0];
    assert_eq!(q.bases_of(&outer), ["Base"]);
}

#[test]
fn docs_skip_children_and_nested_objects_and_keep_text() {
    let page = Page::parse(
        r#"<div class="doc-object doc-class"><h2 id="x"></h2><div class="doc-contents">
<p>Intro</p><table><tr><td>t</td></tr></table><div class="doc-children">kids</div>
<div><h4 class="doc-section-title">Args</h4></div><div class="doc-object doc-class"><p>no</p></div>
</div></div>"#,
    );
    let q = Queries::new(LAYOUT).unwrap();
    let el = q.child_objects(page.root())[0];
    assert_eq!(q.docs_of(&el).as_deref(), Some("Intro"));
}
