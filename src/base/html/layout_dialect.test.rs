//! Unit tests for `layout_dialect`, kept beside the private code they check.

use super::*;
use crate::base::html::Reader;

struct Plain;

const LAYOUT: Layout = Layout {
    object: "div.doc-object",
    kinds: &[
        ("doc-module", "module"),
        ("doc-class", "class"),
        ("doc-function", "function"),
    ],
    anchors: &[],
    heading: "h1, h2, h3",
    signature: "code",
    labels: "small.label",
    contents: "doc-contents",
    docs_skip: ".doc-children",
    bases: "p.bases code",
    nests_in: &["module", "class"],
};

impl LayoutDialect for Plain {
    const LAYOUT: Layout = LAYOUT;
    type Sig = String;
    fn parse_sig(&self, kind: &str, sig: &str, _labels: &[String]) -> String {
        format!("{kind} {sig}")
    }
    fn refine(&self, entry: Entry<String>, parent: Option<&str>) -> Entry<String> {
        if entry.kind == "function" && parent == Some("class") {
            Entry {
                sig: entry.sig + " method",
                ..entry
            }
        } else {
            entry
        }
    }
}

struct Broken;

impl LayoutDialect for Broken {
    const LAYOUT: Layout = Layout {
        object: "div[",
        ..LAYOUT
    };
    type Sig = ();
    fn parse_sig(&self, _kind: &str, _sig: &str, _labels: &[String]) {}
}

const PAGE: &str = r#"<div class="doc-object doc-module"><h1 id="pkg"><code>pkg</code></h1>
<div class="doc-contents"><p>Module doc.</p>
<div class="doc-object doc-class"><h2 id="pkg.Box"><code>Box</code></h2>
<div class="doc-contents"><div class="doc-object doc-function"><h3 id="pkg.Box.put">
<code>put(x)</code><small class="label">async</small></h3></div></div></div>
<div class="doc-object doc-function"><h3 id="pkg.run"><code>run()</code></h3></div>
</div></div>"#;

#[test]
fn members_nest_recursively_under_modules_and_classes() {
    let reader = Reader { dialect: Plain };
    let objects = reader.objects(&Page::parse(PAGE)).unwrap();
    assert_eq!(objects.len(), 1);
    let module = &objects[0];
    assert_eq!(module.name, "pkg");
    assert_eq!(module.docs.as_deref(), Some("Module doc."));
    let names: Vec<&str> = module.members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Box", "run"]);
    let put = &module.members[0].members[0];
    assert_eq!(put.name, "put");
    assert_eq!(put.sig, "function put(x) method");
    assert_eq!(put.labels, ["async"]);
}

#[test]
fn an_object_of_no_known_kind_is_skipped_with_its_children() {
    let page = Page::parse(concat!(
        r#"<div class="doc-object"><div class="doc-object doc-function"><h3 "#,
        r#"id="f"></h3></div></div>"#
    ));
    let objects = Reader { dialect: Plain }.objects(&page).unwrap();
    assert!(objects.is_empty());
}

#[test]
fn an_object_without_a_heading_id_is_skipped() {
    let page = Page::parse(r#"<div class="doc-object doc-function"><p>x</p></div>"#);
    assert!(Reader { dialect: Plain }.objects(&page).unwrap().is_empty());
}

#[test]
fn an_invalid_layout_selector_is_an_error() {
    let page = Page::parse(PAGE);
    assert!(Reader { dialect: Broken }.objects(&page).is_err());
}
