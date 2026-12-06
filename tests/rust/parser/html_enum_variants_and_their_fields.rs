//! html parser tests: html_enum_variants_and_their_fields,
//! html_hidden_tuple_variant_field_is_stripped_not_retyped,
//! html_free_function_signature_and_bounds.

use crate::common::*;
use serde_json::json;
use breakdance::languages::rust::adapt_html;
use breakdance::model::{Kind, Origin};

#[test]
fn html_enum_variants_and_their_fields() {
    let e = rd_page(
        "enum",
        "E in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub enum E {
    A,
    B(u32, &amp;'static str),
    C {
        k: i64,
    },
    D,
}</code></pre>
<h2 id="variants">Variants</h2><div class="variants">
<section id="variant.A" class="variant"><h3 class="code-header">A</h3></section>
<section id="variant.B" class="variant"><h3
class="code-header">B(u32, &amp;'static str)</h3></section>
<section id="variant.C" class="variant"><h3 class="code-header">C</h3></section>
<div class="sub-variant" id="variant.C.fields"><h4>Fields</h4><div
class="sub-variant-field">§<code>k: i64</code></div></div>
<section id="variant.D" class="variant"><h3 class="code-header">D = 5</h3></section></div>"##,
    );
    let root = rd_page("mod crate", "demo - Rust", "");
    let s = adapt_html(&[&root, &e]).unwrap();
    assert_eq!(get(&s, "demo::E::A").kind, Kind::EnumCase);
    assert_eq!(get(&s, "demo::E::D").value.as_deref(), Some("5"));
    assert_eq!(
        get(&s, "demo::E::B.1").ty.as_ref().unwrap().text,
        "&'static str"
    );
    assert_eq!(
        get(&s, "demo::E::B.0").ty.as_ref().unwrap().origin,
        Origin::Builtin
    );
    assert_eq!(get(&s, "demo::E::C.k").ty.as_ref().unwrap().text, "i64");
}

#[test]
fn html_hidden_tuple_variant_field_is_stripped_not_retyped() {
    let root = rd_page("mod crate", "demo - Rust", "");
    let e = rd_page(
        "enum",
        "E in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub enum E {
    B(u8, /* private fields */),
}</code></pre>
<h2 id="variants">Variants</h2><div class="variants">
<section id="variant.B" class="variant"><h3 class="code-header">B(u8, _)</h3></section></div>"##,
    );
    let s = adapt_html(&[&root, &e]).unwrap();
    assert_eq!(get(&s, "demo::E::B.0").ty.as_ref().unwrap().text, "u8");
    assert!(s.symbols.iter().all(|x| x.id != "demo::E::B.1"));
    assert_eq!(get(&s, "demo::E::B").ext["stripped_positions"], json!([1]));
}

#[test]
fn html_free_function_signature_and_bounds() {
    let f = rd_page(
        "fn",
        "make in demo - Rust",
        concat!(
            r##"<pre
        class="rust item-decl"><code>pub const unsafe fn make&lt;T, U&gt;"##,
            r##"(x: T, f: impl Fn(&amp;T) -&gt; U, ...) -&gt; Option&lt;U&gt;<div class="where">where T: Clone,
    U: Default,</div></code></pre>"##
        ),
    );
    let root = rd_page("mod crate", "demo - Rust", "");
    let s = adapt_html(&[&root, &f]).unwrap();
    let m = get(&s, "demo::make");
    assert_eq!(m.kind, Kind::Function);
    assert_eq!(m.modifiers, ["const", "unsafe"]);
    let sig = m.signature.as_ref().unwrap();
    assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "impl Fn(&T) -> U");
    assert_eq!(sig.returns.as_ref().unwrap().text, "Option<U>");
    assert_eq!(m.type_params[0].bounds[0].text, "Clone");
    assert_eq!(m.type_params[1].bounds[0].text, "Default");
}

#[test]
fn html_enum_with_omitted_variants_is_marked_stripped() {
    let root = rd_page("mod crate", "demo - Rust", "");
    let e = rd_page(
        "enum",
        "E in demo - Rust",
        r##"<pre class="rust item-decl"><code>pub enum E {
    A,
    <span class="comment">// some variants omitted</span>
}</code></pre>
<h2 id="variants">Variants</h2><div class="variants">
<section id="variant.A" class="variant"><h3 class="code-header">A</h3></section></div>"##,
    );
    let s = adapt_html(&[&root, &e]).unwrap();
    assert_eq!(get(&s, "demo::E").ext["has_stripped_variants"], json!(true));
}
