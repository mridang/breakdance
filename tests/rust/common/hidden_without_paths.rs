//! Shared fixtures and helpers for the Rust adapter and rule tests.

use super_ast::model::Snapshot;
use super_ast::rust::adapt;

use super::*;

/// One rustdoc page: the skeleton `cargo doc` writes around `body`.
pub fn rd_page(kind: &str, title: &str, body: &str) -> String {
    format!(
        r##"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc"><meta name="rustdoc-vars" data-rustdoc-version="1.96.0 (ac68faa20 2026-05-25)"><title>{title}</title></head><body class="rustdoc {kind}"><nav class="sidebar"><div class="sidebar-crate"><h2><a href="#">demo</a><span class="version">0.2.0</span></h2></div></nav><main><section id="main-content" class="content">{body}</section></main></body></html>"##
    )
}

pub const HTML_ROOT: &str = r##"<dl class="item-table reexports"><dt><code>pub use inner::<a class="struct" href="inner/struct.Pt.html" title="struct demo::inner::Pt">Pt</a> as Renamed;</code></dt></dl><dl class="item-table reexports"><dt><code>pub use <a class="trait" href="https://doc.rust-lang.org/1.96.0/core/clone/trait.Clone.html" title="trait core::clone::Clone">Clone</a>;</code></dt></dl>"##;

pub const HTML_PT: &str = r##"<pre class="rust item-decl"><code>pub struct Pt&lt;T&gt; <div class="where">where T: Copy + 'static,</div>{
    pub x: T,
    <span class="comment">/* private fields */</span>
}</code></pre>
<h2 id="fields">Fields</h2>
<span id="structfield.x" class="structfield section-header"><a href="#structfield.x" class="anchor field">§</a><code>x: T</code></span>
<div class="docblock"><p>The x.</p></div>
<h2 id="implementations">Implementations</h2>
<div id="implementations-list"><details class="toggle implementors-toggle" open><summary><section id="impl-Pt%3CT%3E" class="impl"><h3 class="code-header">impl&lt;T&gt; <a class="struct" href="struct.Pt.html" title="struct demo::inner::Pt">Pt</a>&lt;T&gt;</h3></section></summary><div class="impl-items"><details class="toggle method-toggle" open><summary><section id="method.get" class="method"><h4 class="code-header">pub fn <a href="#method.get" class="fn">get</a>(&amp;self, n: <a class="primitive" href="https://doc.rust-lang.org/1.96.0/std/primitive.usize.html">usize</a>) -&gt; T</h4></section></summary><div class="docblock"><p>Gets.</p></div></details></div></details></div>
<h2 id="trait-implementations">Trait Implementations</h2>
<div id="trait-implementations-list"><details class="toggle implementors-toggle" open><summary><section id="impl-Clone-for-Pt%3CT%3E" class="impl"><h3 class="code-header">impl&lt;T: Clone&gt; <a class="trait" href="https://doc.rust-lang.org/1.96.0/core/clone/trait.Clone.html" title="trait core::clone::Clone">Clone</a> for <a class="struct" href="struct.Pt.html" title="struct demo::inner::Pt">Pt</a>&lt;T&gt;</h3></section></summary></details></div>"##;

pub fn sample() -> Snapshot {
    adapt(SAMPLE).unwrap()
}

pub fn symbol_mut<'a>(snap: &'a mut Snapshot, id: &str) -> &'a mut super_ast::model::Symbol {
    snap.symbols
        .iter_mut()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("{id} not in the sample"))
}
