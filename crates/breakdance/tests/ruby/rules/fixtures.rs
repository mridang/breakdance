//! Snapshot builders and the rule runner the Ruby rule tests share, through the public rules and IR
//! APIs.

pub use breakdance::ir::taxonomy::Code;
pub use breakdance::model::{
    Kind, Param, ParamKind as ModelParam, Signature, Snapshot, Supertype, Symbol, TypeRef,
    Visibility as ModelVisibility,
};
pub use serde_json::json;

const BASE: &str = include_str!("../../fixtures/ruby/snapshots/leakdemo-ruby.json");

/// A snapshot built on the leak demo's base, with the given symbols.
pub fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
    let mut snap: Snapshot = serde_json::from_str(BASE).unwrap();
    snap.symbols = symbols;
    snap
}

/// A public class, with an optional superclass.
pub fn class(id: &str, superclass: Option<&str>) -> Symbol {
    let mut s = Symbol::new(id, Kind::Class, id.rsplit("::").next().unwrap());
    s.visibility = ModelVisibility::Public;
    if let Some(sc) = superclass {
        s.ext.insert("superclass".into(), json!(sc));
    }
    s
}

/// A public module.
pub fn module(id: &str) -> Symbol {
    let mut s = class(id, None);
    s.kind = Kind::Mixin;
    s
}

/// A method of `owner` with the given visibility and parameters.
pub fn method(owner: &str, name: &str, vis: ModelVisibility, params: Vec<Param>) -> Symbol {
    let id = format!("{owner}#{name}");
    let mut s = Symbol::new(&id, Kind::Method, name);
    s.parent = Some(owner.into());
    s.visibility = vis;
    s.signature = Some(Signature {
        params,
        returns: None,
        throws: vec![],
    });
    s
}

/// A singleton method of `owner`, public, with no parameters.
pub fn singleton(owner: &str, name: &str) -> Symbol {
    let mut s = method(owner, name, ModelVisibility::Public, vec![]);
    s.id = format!("{owner}.{name}");
    s.modifiers.push("static".into());
    s
}

/// A parameter with the given kind and optionality.
pub fn param(name: &str, kind: ModelParam, optional: bool) -> Param {
    Param {
        name: name.into(),
        kind,
        ty: None,
        optional,
        default: None,
    }
}

/// The parameter with a declared type.
pub fn typed(mut p: Param, text: &str) -> Param {
    p.ty = Some(TypeRef::text(text));
    p
}

/// The parameter with a default value.
pub fn with_default(mut p: Param, text: &str) -> Param {
    p.default = Some(text.into());
    p
}

/// A property of `owner`, public, optionally read-only.
pub fn property(owner: &str, name: &str, readonly: bool) -> Symbol {
    let id = format!("{owner}#{name}");
    let mut s = Symbol::new(&id, Kind::Property, name);
    s.parent = Some(owner.into());
    s.visibility = ModelVisibility::Public;
    if readonly {
        s.modifiers.push("readonly".into());
    }
    s
}

/// The symbol with a supertype `ty` under `relation`, such as `includes` or `extends`.
pub fn related(mut s: Symbol, relation: &str, ty: &str) -> Symbol {
    s.supertypes.push(Supertype {
        relation: relation.into(),
        ty: TypeRef::text(ty),
    });
    s
}

/// The symbol with its declared return type set to `text`.
pub fn returning(mut s: Symbol, text: &str) -> Symbol {
    s.signature.as_mut().unwrap().returns = Some(TypeRef::text(text));
    s
}

pub use super::run::{messages, run};
