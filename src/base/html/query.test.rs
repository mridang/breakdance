//! Unit tests for `query`, kept beside the private code they check.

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

#[test]
fn an_invalid_selector_in_the_layout_is_an_error() {
    let bad = Layout {
        object: "div[",
        ..LAYOUT
    };
    assert!(Queries::new(bad).is_err());
}

#[test]
fn the_anchor_child_names_a_module_before_its_heading() {
    let page = Page::parse(
        r#"<div class="doc-object doc-module"><a id="pkg"></a><h1 id="pkg.heading"></h1></div>"#,
    );
    let q = Queries::new(LAYOUT).unwrap();
    let el = q.child_objects(page.root())[0];
    assert_eq!(q.path_of(&el, "module").as_deref(), Some("pkg"));
    assert_eq!(q.path_of(&el, "class").as_deref(), Some("pkg.heading"));
}

#[test]
fn the_label_and_signature_come_from_the_heading() {
    let page = Page::parse(concat!(
        r#"<div class="doc-object doc-class"><h2 id="x"><code>A</code><small "#,
        r#"class="label">final</small></h2></div>"#
    ));
    let q = Queries::new(LAYOUT).unwrap();
    let el = q.child_objects(page.root())[0];
    assert_eq!(q.signature_of(&el), "A");
    assert_eq!(q.labels_of(&el), ["final"]);
}
