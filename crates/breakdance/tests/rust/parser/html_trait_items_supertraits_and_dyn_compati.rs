//! html parser tests: html_trait_items_supertraits_and_dyn_compatibility.

use crate::common::*;
use breakdance::languages::rust::adapt_html;
use breakdance::model::Kind;

#[test]
fn html_trait_items_supertraits_and_dyn_compatibility() {
    let tr = rd_page(
        "trait",
        "Tr in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub trait Tr&lt;X&gt;: Clone + Send <div
        class="where">where X: Sized,</div>{
    type Out: Default;
    fn req(&amp;self, a: X) -&gt; Self::Out;
    fn prov(&amp;mut self) where Self: Sized { ... }
}</code></pre>
<div class="methods"><section id="associatedtype.Out" class="method"><h4
class="code-header">type Out: Default</h4></section></div>
<div class="methods"><section id="tymethod.req" class="method"><h4
class="code-header">fn req(&amp;self, a: X) -&gt; Self::Out</h4></section></div>
<div class="methods"><section id="method.prov" class="method"><h4
class="code-header">fn prov(&amp;mut self)<div
class="where">where Self: Sized,</div></h4></section></div>
<h2 id="dyn-compatibility">Dyn Compatibility</h2><div
class="dyn-compatibility-info"><p>This trait is <b>not</b> dyn compatible.</p></div>"##,
    );
    let root = rd_page("mod crate", "demo - Rust", "");
    let s = adapt_html(&[&root, &tr]).unwrap();
    let t = get(&s, "demo::Tr");
    assert_eq!(t.kind, Kind::Trait);
    assert_eq!(t.type_params[0].name, "X");
    assert_eq!(t.type_params[0].bounds[0].text, "Sized");
    let rels: Vec<_> = t
        .supertypes
        .iter()
        .map(|x| (x.relation.as_str(), x.ty.text.as_str()))
        .collect();
    assert_eq!(rels, [("extends", "Clone"), ("extends", "Send")]);
    assert_eq!(t.ext["dyn_compatible"], false);
    let req = get(&s, "demo::Tr::req");
    assert_eq!(req.kind, Kind::Method);
    assert!(req.modifiers.is_empty());
    assert_eq!(
        req.signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "Self::Out"
    );
    assert!(
        get(&s, "demo::Tr::prov")
            .modifiers
            .contains(&"default".to_string())
    );
    assert_eq!(get(&s, "demo::Tr::Out").kind, Kind::TypeAlias);
}

#[test]
fn html_where_self_bound_reads_as_a_supertrait() {
    let root = rd_page("mod crate", "demo - Rust", "");
    let colon = rd_page(
        "trait",
        "Co in demo - Rust",
        r##"<pre
        class="rust item-decl"><code>pub trait Co: Base&lt;Assoc = u8&gt; { }</code></pre>"##,
    );
    let wh = rd_page(
        "trait",
        "Wh in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub trait Wh<div
        class="where">where Self: Base&lt;Assoc = u8&gt;,</div>{ }</code></pre>"##,
    );
    let s = adapt_html(&[&root, &colon, &wh]).unwrap();
    let rels = |id: &str| -> Vec<(String, String)> {
        get(&s, id)
            .supertypes
            .iter()
            .map(|x| (x.relation.clone(), x.ty.text.clone()))
            .collect()
    };
    assert_eq!(
        rels("demo::Co"),
        [("extends".to_string(), "Base<Assoc = u8>".to_string())]
    );
    assert_eq!(rels("demo::Wh"), rels("demo::Co"));
}

/// A provided method's `where Self: Sized` is a clause of the method, not a supertrait of the trait,
/// and a trait with no dyn-compatibility note is dyn compatible.
#[test]
fn html_method_where_self_sized_is_not_a_supertrait_and_a_plain_trait_is_dyn_compatible() {
    let tr = rd_page(
        "trait",
        "Sh in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub trait Sh {
    // Provided method
    fn scaled(&amp;self) <div class="where">where Self: Sized</div>;
}</code></pre>
<div class="methods"><section id="method.scaled" class="method"><h4
class="code-header">fn scaled(&amp;self)<div class="where">where Self: Sized</div></h4></section></div>"##,
    );
    let root = rd_page("mod crate", "demo - Rust", "");
    let s = adapt_html(&[&root, &tr]).unwrap();
    let t = get(&s, "demo::Sh");
    assert!(t.supertypes.is_empty());
    assert_eq!(t.ext["dyn_compatible"], true);
}

/// A trait-level `where Self: Sized` is a supertrait of the trait, as before.
#[test]
fn html_trait_level_where_self_sized_is_a_supertrait() {
    let tr = rd_page(
        "trait",
        "Sh in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub trait Sh <div class="where">where Self: Sized</div>{
    fn area(&amp;self) -&gt; f64;
}</code></pre>"##,
    );
    let root = rd_page("mod crate", "demo - Rust", "");
    let s = adapt_html(&[&root, &tr]).unwrap();
    let t = get(&s, "demo::Sh");
    let rels: Vec<_> = t
        .supertypes
        .iter()
        .map(|x| (x.relation.as_str(), x.ty.text.as_str()))
        .collect();
    assert_eq!(rels, [("extends", "Sized")]);
}
