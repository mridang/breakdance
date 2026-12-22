//! Symbol builders shared by the Dart rule tests.

use breakdance::model::{
    Kind, Param, ParamKind, Signature, Supertype, Symbol, TypeRef, Visibility,
};

pub fn class(name: &str) -> Symbol {
    public(Symbol::new(format!("pkg.{name}"), Kind::Class, name))
}

pub fn public(mut s: Symbol) -> Symbol {
    s.visibility = Visibility::Public;
    s
}

pub fn member(class: &str, name: &str, kind: Kind, ty: Option<&str>) -> Symbol {
    let mut s = public(Symbol::new(format!("pkg.{class}.{name}"), kind, name));
    s.parent = Some(format!("pkg.{class}"));
    s.ty = ty.map(TypeRef::text);
    s
}

pub fn method(
    class: &str,
    name: &str,
    params: &[(&str, &str, bool)],
    returns: Option<&str>,
) -> Symbol {
    let mut s = member(class, name, Kind::Method, None);
    s.signature = Some(Signature {
        params: params
            .iter()
            .map(|(n, t, optional)| param(n, t, *optional, ParamKind::Positional))
            .collect(),
        returns: returns.map(TypeRef::text),
        throws: vec![],
    });
    s
}

pub fn param(name: &str, ty: &str, optional: bool, kind: ParamKind) -> Param {
    Param {
        name: name.into(),
        kind,
        ty: Some(TypeRef::text(ty)),
        optional,
        default: None,
    }
}

pub fn with_modifiers(mut s: Symbol, words: &[&str]) -> Symbol {
    s.modifiers = words.iter().map(|w| w.to_string()).collect();
    s
}

pub fn with_supers(mut s: Symbol, supers: &[&str]) -> Symbol {
    s.supertypes = supers
        .iter()
        .map(|t| Supertype {
            relation: "extends".into(),
            ty: TypeRef::text(*t),
        })
        .collect();
    s
}

pub fn constrained_to(mut s: Symbol, types: &[&str]) -> Symbol {
    s.supertypes = types
        .iter()
        .map(|t| Supertype {
            relation: "on".into(),
            ty: TypeRef::text(*t),
        })
        .collect();
    s
}

pub fn mixin(name: &str, constraints: &[&str]) -> Symbol {
    constrained_to(
        public(Symbol::new(format!("pkg.{name}"), Kind::Mixin, name)),
        constraints,
    )
}
