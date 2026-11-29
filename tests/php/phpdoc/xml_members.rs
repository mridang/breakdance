//! structure.xml: method, property and constant members.

use super::*;

#[test]
fn method_params_returns_and_throws_come_from_the_xml() {
    let s = snap();
    let m = sym(&s, "N1\\C::make()");
    assert_eq!(m.kind, Kind::Method);
    assert_eq!(m.parent.as_deref(), Some("N1\\C"));
    assert_eq!(m.modifiers, ["static"]);
    let sig = m.signature.as_ref().expect("signature");
    let names: Vec<&str> = sig.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["count", "sink"]);
    assert_eq!(
        sig.params[0].ty.as_ref().map(|t| t.text.as_str()),
        Some("int")
    );
    assert_eq!(sig.params[0].default.as_deref(), Some("0"));
    assert!(sig.params[0].optional);
    assert_eq!(sig.params[1].kind, ParamKind::ByRef);
    assert_eq!(
        sig.params[1].ty.as_ref().map(|t| t.text.as_str()),
        Some("array<string,string>")
    );
    let ret = sig.returns.as_ref().expect("returns from @return");
    assert_eq!(ret.text, "\\N1\\C|null");
    assert_eq!(ret.nullable, Some(true));
    assert_eq!(sig.throws.len(), 1);
    assert_eq!(sig.throws[0].text, "\\RuntimeException");
    assert_eq!(
        m.deprecated.as_ref().and_then(|d| d.since.as_deref()),
        Some("4.0")
    );
}

#[test]
fn property_constant_and_constructor() {
    let s = snap();
    let p = sym(&s, "N1\\C::$x");
    assert_eq!(p.kind, Kind::Property);
    assert_eq!(p.visibility, Visibility::Private);
    assert_eq!(p.ty.as_ref().map(|t| t.text.as_str()), Some("?int"));
    let k = sym(&s, "N1\\C::K");
    assert_eq!(k.kind, Kind::Constant);
    assert_eq!(k.value.as_deref(), Some("3"));
    let ctor = sym(&s, "N4\\C::__construct()");
    assert_eq!(ctor.kind, Kind::Constructor);
    assert_eq!(ctor.visibility, Visibility::Protected);
    assert_eq!(ctor.type_params.len(), 1);
    assert_eq!(ctor.type_params[0].name, "T");
}

#[test]
fn inherited_members_belong_to_the_declaring_class() {
    let s = snap();
    assert!(s.symbols.iter().all(|x| x.id != "N1\\C::inherited()"));
}
