//! Methods, properties and bases read from rendered HTML pages.

use crate::common::*;
use breakdance::languages::python::parser::adapt_html;
use breakdance::model::*;

#[test]
fn html_method_drops_self_and_static_method_keeps_its_parameter() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    let method = get(&s, "pkg.Base.method");
    assert_eq!(method.kind, Kind::Method);
    assert_eq!(method.signature.as_ref().unwrap().params.len(), 1);
    assert_eq!(param(method, 0).name, "value");
    let build = get(&s, "pkg.Base.build");
    assert!(build.modifiers.contains(&"static".to_string()));
    assert_eq!(param(build, 0).name, "x");
}

#[test]
fn html_property_is_a_property_typed_by_its_annotation() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    let size = get(&s, "pkg.Base.size");
    assert_eq!(size.kind, Kind::Property);
    assert_eq!(size.ty.as_ref().unwrap().text, "int");
}

/// A frozen dataclass whose field `unit` has a default, so its heading is in the class body
/// (class-attribute) and is also set per instance (instance-attribute).
const FROZEN_PAGE: &str = r##"<div class="doc doc-object doc-module"><a id="m"></a><h1>m</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-class"><h2 id="m.D" class="doc doc-heading"><code>D</code></h2>
<div class="doc doc-contents">
<details class="mkdocstrings-source"><summary>Source code in <code>m.py</code></summary>
<pre class="highlight"><code>@dataclass(frozen=True)
class D:
    total: int
    unit: str = ""
</code></pre></details>
<div class="doc doc-children">
<div class="doc doc-object doc-attribute"><h3 id="m.D.total" class="doc doc-heading"><code>total</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-instance-attribute"><code>instance-attribute</code></small></span></h3></div>
<div class="doc doc-object doc-attribute"><h3 id="m.D.unit" class="doc doc-heading"><code>unit = ''</code>
<span class="doc doc-labels"><small class="doc doc-label doc-label-class-attribute"><code>class-attribute</code></small><small class="doc doc-label doc-label-instance-attribute"><code>instance-attribute</code></small></span></h3></div>
</div></div></div>
</div></div></div>"##;

#[test]
fn html_dataclass_field_with_a_default_is_an_instance_field_and_a_frozen_one_is_read_only() {
    let s = adapt_html(&[FROZEN_PAGE]).unwrap();
    let unit = get(&s, "m.D.unit");
    assert_eq!(unit.kind, Kind::Field);
    assert!(!unit.modifiers.contains(&"static".to_string()));
    assert!(unit.modifiers.contains(&"readonly".to_string()));
    assert_eq!(unit.ty.as_ref().unwrap().text, "str");
}

#[test]
fn html_bases_are_read_as_written_and_inherited_members_come_from_them() {
    let page = r##"<div class="doc doc-object doc-module"><a id="m"></a><h1>m</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-class"><h2 id="m.Base" class="doc doc-heading"><code>Base</code></h2>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-function"><h3 id="m.Base.go"
class="doc doc-heading"><code>go(value)</code></h3></div>
</div></div></div>
<div class="doc doc-object doc-class"><h2 id="m.Sub" class="doc doc-heading"><code>Sub</code></h2>
<div class="doc doc-contents"><p class="doc doc-class-bases">Bases: <code><span
title="">Base</span></code></p></div></div>
</div></div></div>"##;
    let s = adapt_html(&[page]).unwrap();
    let sub = get(&s, "m.Sub");
    assert_eq!(sub.supertypes[0].ty.text, "Base");
    assert_eq!(get(&s, "m.Sub.go").ext["inherited_from"], "m.Base.go");
}
