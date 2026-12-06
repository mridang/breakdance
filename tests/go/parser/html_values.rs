//! Checks constants, variables, generics, variadics and deprecation read from pkg.go.dev pages.

use crate::common::*;
use breakdance::languages::go::parser::adapt_html;
use breakdance::model::*;

#[test]
fn html_values_generics_and_variadics() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-constants"><pre>const (
	// A is first.
	A Mode = iota
	B
	C, D = 1, 2
)</pre><p>Modes.</p><pre>const Pi = 3.14</pre></section>
<section class="Documentation-variables"><pre>var ErrX = <a
href="/errors#New">errors.New</a>("x")</pre></section>
<h3 id="Map" data-kind="function">func Map</h3>
<pre>func Map[T, U any](in []T, f func(T) U, rest ...<a
href="/ex.com/m/p#Opt">Opt</a>) (out []U, err error)</pre>
<p>Map maps.</p><p>Deprecated: use Other.</p>
<h3 id="Box" data-kind="type">type Box</h3>
<pre>type Box[K comparable, V any] struct {
	Key K `json:"key"`
	<a href="/io#Reader">io.Reader</a>
	A, B <a href="/builtin#int">int</a>
}</pre>
<h4 id="Box.Get" data-kind="method">func (b *Box) Get</h4>
<pre>func (b *Box[K, V]) Get(k K) (V, <a href="/builtin#bool">bool</a>)</pre>
<h3 id="Kind" data-kind="type">type Kind</h3>
<pre>type Kind <a href="/builtin#int">int</a></pre>
<h3 id="Al" data-kind="type">type Al</h3>
<pre>type Al = <a href="/net/http#Client">http.Client</a></pre>
</body></html>"#;
    let s = adapt_html(&[page]).unwrap();
    let m = "ex.com/m/p";
    let f = find(&s, &format!("{m}.Map"));
    let sig = f.signature.as_ref().unwrap();
    assert_eq!(f.type_params.len(), 2);
    assert_eq!(sig.params.len(), 3);
    assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "[]T");
    assert_eq!(sig.params[0].ty.as_ref().unwrap().args.len(), 0);
    assert_eq!(sig.params[2].kind, ParamKind::Variadic);
    assert_eq!(sig.params[2].ty.as_ref().unwrap().text, format!("{m}.Opt"));
    assert_eq!(sig.returns.as_ref().unwrap().text, "([]U, error)");
    assert_eq!(
        f.deprecated.as_ref().unwrap().message.as_deref(),
        Some("use Other.")
    );
    let a = find(&s, &format!("{m}.A"));
    assert_eq!(a.kind, Kind::Constant);
    assert_eq!(a.ty.as_ref().unwrap().text, format!("{m}.Mode"));
    assert_eq!(find(&s, &format!("{m}.D")).value.as_deref(), Some("1, 2"));
    assert_eq!(
        find(&s, &format!("{m}.Pi")).ty.as_ref().unwrap().text,
        "untyped float"
    );
    assert_eq!(find(&s, &format!("{m}.ErrX")).kind, Kind::Variable);
    let b = find(&s, &format!("{m}.Box"));
    assert_eq!(b.kind, Kind::Struct);
    assert_eq!(b.supertypes[0].ty.text, "io.Reader");
    let key = find(&s, &format!("{m}.Box.Key"));
    assert_eq!(key.ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(key.ext["tag"], "`json:\"key\"`");
    assert_eq!(
        find(&s, &format!("{m}.Box.B")).ty.as_ref().unwrap().text,
        "int"
    );
    let g = find(&s, &format!("{m}.Box.Get"));
    assert_eq!(g.modifiers, ["pointer-receiver"]);
    assert_eq!(
        g.signature.as_ref().unwrap().params[0]
            .ty
            .as_ref()
            .unwrap()
            .origin,
        Origin::TypeParam
    );
    assert_eq!(find(&s, &format!("{m}.Kind")).modifiers, ["defined"]);
    assert_eq!(find(&s, &format!("{m}.Al")).modifiers, ["alias"]);
    assert!(
        s.unresolved
            .iter()
            .all(|u| !u.reason.contains("not understood"))
    );
}
