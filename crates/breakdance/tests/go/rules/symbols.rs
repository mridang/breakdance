//! Type and symbol builders shared by the Go rule tests.

use super::*;

/// Builds a type reference with the given text and no origin or arguments.
pub fn ty(text: &str) -> TypeRef {
    TypeRef {
        text: text.into(),
        origin: Origin::Unknown,
        target: None,
        args: vec![],
        nullable: None,
    }
}

/// Builds a public symbol of the given id, kind and parent at a fixed location.
pub fn make_symbol(id: &str, kind: Kind, parent: Option<&str>) -> ModelSymbol {
    ModelSymbol {
        id: id.into(),
        kind,
        name: id.rsplit('.').next().unwrap().into(),
        parent: parent.map(Into::into),
        visibility: Visibility::Public,
        modifiers: vec![],
        type_params: vec![],
        supertypes: vec![],
        signature: None,
        ty: None,
        value: None,
        deprecated: None,
        internal: false,
        docs: None,
        annotations: vec![],
        location: Some(Location {
            linked: false,
            file: "lib.go".into(),
            line: Some(7),
        }),
        ext: BTreeMap::new(),
    }
}

/// Builds a variable of the given id and type text.
pub fn make_variable(id: &str, text: &str) -> ModelSymbol {
    let mut s = make_symbol(id, Kind::Variable, Some("example.com/lib"));
    s.ty = Some(ty(text));
    s
}

/// Builds a type alias with the given modifier keyword and underlying type text.
pub fn make_type_alias(id: &str, modifier: &str, text: &str) -> ModelSymbol {
    let mut s = make_symbol(id, Kind::TypeAlias, Some("example.com/lib"));
    s.modifiers = vec![modifier.into()];
    s.ty = Some(ty(text));
    s
}

/// Builds a function whose parameters are (name, type text) pairs and whose result is optional.
pub fn make_function(id: &str, params: &[(&str, &str)], returns: Option<&str>) -> ModelSymbol {
    let mut s = make_symbol(id, Kind::Function, Some("example.com/lib"));
    s.signature = Some(Signature {
        params: params
            .iter()
            .map(|(name, text)| ModelParam {
                name: (*name).into(),
                kind: ParamKind::Positional,
                ty: Some(ty(text)),
                optional: false,
                default: None,
            })
            .collect(),
        returns: returns.map(ty),
        throws: vec![],
    });
    s
}
