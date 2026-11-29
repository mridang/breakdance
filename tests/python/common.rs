//! Shared fixtures and snapshot helpers for the Python integration tests.

use super_ast::model::*;
use super_ast::python::parser::adapt;

pub const SAMPLE: &str =
    include_str!("../fixtures/python/samples/zitadel_client.griffe.sample.json");

pub fn snap() -> Snapshot {
    adapt(SAMPLE).unwrap()
}

pub const HTML_PAGE: &str = r##"<html><body>
<div class="doc doc-object doc-module">
<a id="pkg"></a>
<h1 id="pkg_1">pkg</h1>
<div class="doc doc-contents first"><p>Module doc.</p>
<div class="doc doc-children">
<div class="doc doc-object doc-attribute">
<h2 id="pkg.LIMIT" class="doc doc-heading"><code class="highlight language-python">LIMIT: int = 5</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-module-attribute"><code>module-attribute</code></small></span></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.pos" class="doc doc-heading"><code class="highlight language-python">pos(a: int, /, b=None, *, c: float = 1.5) -&gt; str</code></h2>
<div class="doc doc-contents "><p>Positional.</p></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.spread" class="doc doc-heading"><code class="highlight language-python">spread(a, *rest: int, k: str = &#39;x&#39;, **kw: str)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-class">
<h2 id="pkg.Base" class="doc doc-heading"><code>Base</code></h2>
<div class="doc doc-contents ">
<p class="doc doc-class-bases">Bases: <code><span title="">ValueError</span></code>, <code><span title="">Mixin</span></code></p>
<div class="doc doc-children">
<div class="doc doc-object doc-function">
<h3 id="pkg.Base.method" class="doc doc-heading"><code class="highlight language-python">method(value: int = 2) -&gt; None</code></h3>
<div class="doc doc-contents "><p>Do it.</p>
<p><span class="doc-section-title">Parameters:</span></p>
<table><tbody><tr class="doc-section-item"><td><code>value</code></td></tr></tbody></table></div></div>
<div class="doc doc-object doc-function">
<h3 id="pkg.Base.build" class="doc doc-heading"><code class="highlight language-python">build(x: str) -&gt; Base</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-staticmethod"><code>staticmethod</code></small></span></h3>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-attribute">
<h3 id="pkg.Base.size" class="doc doc-heading"><code class="highlight language-python">size: int</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-property"><code>property</code></small></span></h3>
<div class="doc doc-contents "></div></div>
</div></div></div>
</div></div>
<div class="doc doc-object doc-module">
<a id="pkg.sub"></a>
<h1 id="pkg.sub_1">pkg.sub</h1>
<div class="doc doc-contents first"><div class="doc doc-children">
<div class="doc doc-object doc-function">
<h2 id="pkg.sub.f" class="doc doc-heading"><code class="highlight language-python">f()</code></h2>
<div class="doc doc-contents "></div></div>
</div></div></div>
</body></html>"##;

pub fn param(s: &Symbol, i: usize) -> &Param {
    &s.signature.as_ref().expect("callable").params[i]
}

pub fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

pub fn mini(extra_member: &str) -> String {
    format!(
        r#"{{"pkg":{{"kind":"module","name":"pkg","exports":null,"imports":{{"deprecated":"warnings.deprecated"}},"members":{{{extra_member}}}}}}}"#
    )
}

pub fn origins(t: &TypeRef, out: &mut Vec<Origin>) {
    out.push(t.origin);
    for a in &t.args {
        origins(a, out);
    }
}
