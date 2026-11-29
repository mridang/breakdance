//! html parser tests: html_trait_items_supertraits_and_dyn_compatibility.

use crate::common::*;
use super_ast::model::Kind;
use super_ast::rust::adapt_html;

#[test]
fn html_trait_items_supertraits_and_dyn_compatibility() {
    let tr = rd_page(
        "trait",
        "Tr in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub trait Tr&lt;X&gt;: Clone + Send <div class="where">where X: Sized,</div>{
    type Out: Default;
    fn req(&amp;self, a: X) -&gt; Self::Out;
    fn prov(&amp;mut self) where Self: Sized { ... }
}</code></pre>
<div class="methods"><section id="associatedtype.Out" class="method"><h4 class="code-header">type Out: Default</h4></section></div>
<div class="methods"><section id="tymethod.req" class="method"><h4 class="code-header">fn req(&amp;self, a: X) -&gt; Self::Out</h4></section></div>
<div class="methods"><section id="method.prov" class="method"><h4 class="code-header">fn prov(&amp;mut self)<div class="where">where Self: Sized,</div></h4></section></div>
<h2 id="dyn-compatibility">Dyn Compatibility</h2><div class="dyn-compatibility-info"><p>This trait is <b>not</b> dyn compatible.</p></div>"##,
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
