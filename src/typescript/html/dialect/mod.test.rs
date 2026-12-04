//! Unit tests for the TypeScript dialect, kept beside the code they check.

use super::*;

fn objects(title: &str, body: &str) -> Vec<Entry<TsSig>> {
    let text = format!(
        r#"<html><body><div class="col-content"><div class="tsd-page-title"><ul
        class="tsd-breadcrumb"><li><a>Store</a></li></ul><h1>{title}</h1></div>{body}</div></body></html>"#
    );
    TypeScript.objects(&Page::parse(&text)).unwrap()
}

#[test]
fn a_page_without_a_declaration_title_has_no_objects() {
    assert!(objects("Hello", "").is_empty());
}

#[test]
fn a_class_page_nests_its_members_and_merges_accessors() {
    let body = r#"<section class="tsd-member"><h3><span>size</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature"><span
class="tsd-kind-get-signature">get</span> size(): number</div></li>
<li><div class="tsd-signature"><span
class="tsd-kind-set-signature">set</span> size(v: number): void</div></li></ul></section>"#;
    let out = objects("Class Store", body);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].kind, "class");
    assert_eq!(out[0].members.len(), 1);
    let property = &out[0].members[0];
    assert_eq!(
        (property.kind, property.path.as_str()),
        ("property", "Store#size")
    );
    assert_eq!(property.sig.accessor, Some("get/set"));
}

#[test]
fn a_member_without_a_name_becomes_a_note() {
    let body = r#"<section class="tsd-member"><h3><span></span></h3></section>"#;
    let out = objects("Class Store", body);
    assert_eq!(out[0].members[0].kind, "unresolved");
}
