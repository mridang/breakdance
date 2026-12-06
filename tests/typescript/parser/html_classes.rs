//! TypeScript parser tests: html classes.

use crate::common::*;
use breakdance::model::*;

#[test]
fn html_class_members_keep_modifiers_visibility_docs_and_location() {
    let body = r##"
<section class="tsd-panel tsd-comment"><div
class="tsd-comment tsd-typography"><p>A store.</p></div></section>
<section class="tsd-panel tsd-member"><h3 id="value"><code
class="tsd-tag">Readonly</code><span>value</span></h3>
<div class="tsd-signature"><span class="tsd-kind-property">value</span><span
class="tsd-signature-symbol">:</span> <span class="tsd-signature-type">T</span></div>
<div class="tsd-comment tsd-typography"><p>the value</p></div>
<aside class="tsd-sources"><ul><li>Defined in index.ts:7</li></ul></aside></section>
<section class="tsd-panel tsd-member tsd-is-protected"><h3 id="get"><code
class="tsd-tag">Protected</code><span>get</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature">get(key: string): T | undefined</div>
<div class="tsd-description"><div class="tsd-comment tsd-typography"><p>Gets it.</p></div>
<h4 class="tsd-returns-title">Returns T | undefined</h4>
<div class="tsd-comment"><div
class="tsd-tag-deprecated"><h4>Deprecated</h4><p>use fetch</p></div></div>
<aside class="tsd-sources"><ul><li>Defined in index.ts:9</li></ul></aside></div></li></ul></section>
"##;
    let title = r#"Class Store&lt;T&gt;<code class="tsd-tag">Abstract</code>"#;
    let page = html_page(&[], "Store", title, body);
    let s = html_snapshot(&[page]);

    let class = sym(&s, "Store");
    assert_eq!(class.kind, Kind::Class);
    assert_eq!(class.modifiers, vec!["abstract"]);
    assert_eq!(class.type_params[0].name, "T");
    assert_eq!(class.docs.as_deref(), Some("A store."));
    assert_eq!(class.visibility, Visibility::Public);

    let value = sym(&s, "Store#value");
    assert_eq!(value.kind, Kind::Property);
    assert_eq!(value.modifiers, vec!["readonly"]);
    let ty = value.ty.as_ref().unwrap();
    assert_eq!((ty.text.as_str(), ty.origin), ("T", Origin::TypeParam));
    assert_eq!(value.docs.as_deref(), Some("the value"));
    let l = value.location.as_ref().unwrap();
    assert_eq!((l.file.as_str(), l.line), ("index.ts", Some(7)));

    let get = sym(&s, "Store#get(string)");
    assert_eq!(get.kind, Kind::Method);
    assert_eq!(get.visibility, Visibility::Protected);
    assert_eq!(get.docs.as_deref(), Some("Gets it."));
    assert_eq!(
        get.deprecated.as_ref().unwrap().message.as_deref(),
        Some("use fetch")
    );
    assert_eq!(
        get.signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "T | undefined"
    );
}
