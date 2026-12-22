//! Unit tests for `page`, kept beside the code they check.

use super::*;

fn page(title: &str, body: &str) -> Option<TsPage> {
    TsPage::read(&format!(
        r#"<html><body><div class="col-content"><div class="tsd-page-title"><ul
class="tsd-breadcrumb"><li><a>Lib</a></li><li><a>Store</a></li></ul><h1>{title}</h1></div>{body}
</div></body></html>"#
    ))
}

#[test]
fn a_page_without_a_declaration_title_is_not_read() {
    assert!(page("Hello", "").is_none());
}

#[test]
fn the_breadcrumb_gives_the_id_and_the_title_the_kind_and_generics() {
    let store = page(
        r#"Class Store&lt;T&gt;<code class="tsd-tag">Abstract</code>"#,
        "",
    )
    .unwrap();
    assert_eq!(
        (store.kind(), store.id()),
        (Kind::Class, "Lib.Store".to_string())
    );
    assert_eq!(store.parent().as_deref(), Some("Lib"));
    assert_eq!(store.generics().tparams.as_deref(), Some("<T>"));
    assert!(store.labels().has("Abstract"));
}

#[test]
fn a_variable_labelled_const_is_a_constant() {
    let limit = page(r#"Variable Store<code class="tsd-tag">Const</code>"#, "").unwrap();
    assert_eq!(limit.kind(), Kind::Constant);
}

#[test]
fn a_member_lists_its_signatures_as_slots() {
    let body = r#"<section class="tsd-member"><h3><span>size</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature"><span
class="tsd-kind-get-signature">get</span> size(): number</div></li>
<li><div class="tsd-signature">set size(v: number): void</div></li></ul></section>"#;
    let store = page("Class Store", body).unwrap();
    let members = store.members();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].base(), "Lib.Store#size");
    let slots = members[0].slots();
    assert_eq!(slots.len(), 2);
    assert_eq!(slots[0].class(), Some(Slot::GET));
    assert_eq!(slots[1].class(), Some(Slot::SET));
    assert!(slots.iter().all(Slot::is_accessor));
}

#[test]
fn a_member_without_listed_signatures_is_its_own_slot() {
    let body = r#"<section class="tsd-member tsd-is-private"><h3><code
class="tsd-tag">Static</code><span>count</span></h3><div class="tsd-signature"><span
class="tsd-kind-property">count</span>: number = 0</div></section>"#;
    let store = page("Class Store", body).unwrap();
    let count = store.members()[0];
    assert_eq!(count.base(), "Lib.Store.count");
    assert_eq!(count.visibility(), Visibility::Private);
    let slot = count.slots()[0];
    assert_eq!(slot.role(), "property");
    assert_eq!(slot.sig().value.as_deref(), Some("0"));
}

#[test]
fn a_slot_reads_its_doc_comment_sources_and_defaults() {
    let body = r#"<section class="tsd-member"><h3><span>run</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature">run(a?: number): void</div>
<div class="tsd-description"><code class="tsd-tag">Beta</code><div class="tsd-comment"><p>Runs.</p>
<div class="tsd-tag-deprecated"><p>Gone.</p></div></div><div class="tsd-parameters"><ul
class="tsd-parameter-list"><li><span class="tsd-kind-parameter">a</span>: number = 2</li></ul>
</div><aside class="tsd-sources"><p>Overrides Base.run</p><ul><li>Defined in src\run.ts:4</li>
</ul></aside></div></li></ul></section>"#;
    let store = page("Class Store", body).unwrap();
    let slot = store.members()[0].slots()[0];
    assert_eq!(slot.default_of("a").as_deref(), Some("2"));
    let doc = slot.doc();
    assert_eq!(doc.text().as_deref(), Some("Runs."));
    assert_eq!(doc.deprecated().unwrap().message.as_deref(), Some("Gone."));
    assert_eq!(doc.annotations(), vec!["@beta"]);
    assert_eq!(doc.location().unwrap().file, "src/run.ts");
    assert_eq!(doc.notes(), vec![("overwrites", "Base.run")]);
}

#[test]
fn the_page_comment_leaves_out_the_members_comments() {
    let body = r#"<div class="tsd-comment tsd-typography"><p>Own.</p></div>
<section class="tsd-member"><div class="tsd-comment tsd-typography"><p>Member.</p></div>
</section>"#;
    let store = page("Class Store", body).unwrap();
    assert_eq!(store.doc().text().as_deref(), Some("Own."));
}

#[test]
fn supertypes_come_from_the_hierarchy_and_the_panels_once_each() {
    let body = r#"<section class="tsd-panel tsd-hierarchy"><h4>Hierarchy</h4><ul
class="tsd-hierarchy"><li class="tsd-hierarchy-item"><a href="Base.html">Base</a><ul
class="tsd-hierarchy"><li class="tsd-hierarchy-item"><span
class="tsd-hierarchy-target">Store</span></li></ul></li></ul></section>
<section class="tsd-panel"><h4>Extends</h4><ul class="tsd-hierarchy"><li><a
href="Base.html">Base</a></li></ul></section><section class="tsd-panel"><h4>Implements</h4><ul
class="tsd-hierarchy"><li><a href="../interfaces/Shape.html">Shape</a></li></ul></section>"#;
    let store = page("Class Store", body).unwrap();
    let supers: Vec<(&str, &str)> = store.supertypes().iter().map(|s| (s.0, s.text())).collect();
    assert_eq!(supers, vec![("extends", "Base"), ("implements", "Shape")]);
    assert_eq!(
        store.supertypes()[1].targets().collect::<Vec<_>>(),
        vec!["Shape"]
    );
}

#[test]
fn an_interface_signature_prints_its_call_signatures() {
    let body = r#"<div class="tsd-signature">interface Store {<br/> port: number;<br/>
(x: number): string;<br/> &lt;U&gt;(v: U): U;<br/>}</div>"#;
    let store = page("Interface Store", body).unwrap();
    let calls = store.call_signatures();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].0.tparams.as_deref(), Some("<U>"));
}

#[test]
fn a_parameter_default_is_read_from_the_signature_not_the_description() {
    let doc = scraper::Html::parse_fragment(
        r#"<ul><li><span><span class="tsd-kind-parameter">runner</span>: <span
class="tsd-signature-type">Runner</span><span class="tsd-signature-symbol"> = run</span></span>
<div class="tsd-comment"><p>Program runner (injectable for testing).</p></div></li></ul>"#,
    );
    let li = crate::base::html::Node(doc.root_element())
        .first("li")
        .unwrap();
    assert_eq!(Slot::default(li).as_deref(), Some("runner = run"));
}

#[test]
fn a_title_list_gains_the_bounds_the_declaration_prints() {
    let box_page = page(
        "Interface Store&lt;T&gt;",
        r#"<div class="tsd-signature">interface Store&lt;T extends object&gt; {</div>"#,
    )
    .unwrap();
    let params = box_page.generics().type_params();
    assert_eq!(params.len(), 1);
    assert_eq!(params[0].bounds[0].text, "object");
}

#[test]
fn a_title_list_is_kept_without_a_declaration() {
    let box_page = page("Interface Store&lt;T&gt;", "").unwrap();
    assert_eq!(box_page.generics().tparams.as_deref(), Some("<T>"));
}

#[test]
fn the_page_and_its_members_are_located_by_their_source_links() {
    let aside = |line| {
        format!(
            r#"<aside class="tsd-sources"><ul><li>Defined in <a
href="https://github.com/o/r/blob/0a1b2c3d4e/src/store.ts#L{line}">store.ts:{line}</a></li></ul>
</aside>"#
        )
    };
    let body = format!(
        r#"{}<section class="tsd-member"><h3><span>size</span></h3>
<div class="tsd-signature">size: number</div>{}</section>"#,
        aside(3),
        aside(5)
    );
    let store = page("Class Store", &body).unwrap();
    let at = |doc: Doc<'_>| doc.location().map(|l| (l.file, l.line));
    assert_eq!(at(store.doc()), Some(("src/store.ts".to_string(), Some(3))));
    let members = store.members();
    assert_eq!(
        at(members[0].slots()[0].doc()),
        Some(("src/store.ts".to_string(), Some(5)))
    );
}
