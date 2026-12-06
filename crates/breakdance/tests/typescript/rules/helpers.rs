//! Snapshot builders shared by the TypeScript rule tests.

use breakdance::model::*;
use breakdance::model::{ParamKind as ModelParamKind, Visibility as ModelVisibility};

pub fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
    Snapshot {
        schema_version: breakdance::model::SCHEMA_VERSION,
        language: "typescript".into(),
        package: "demo".into(),
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

/// A top-level or nested member. TypeScript members of a container are `Parent.name`.
pub fn member(parent: Option<&str>, name: &str, kind: Kind) -> Symbol {
    let id = match parent {
        Some(p) => format!("{p}.{name}"),
        None => name.to_string(),
    };
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    s.visibility = ModelVisibility::Public;
    s
}

pub fn class(name: &str) -> Symbol {
    member(None, name, Kind::Class)
}

/// A callable whose id carries its parameter list, as the TypeScript adapter writes it.
pub fn callable(
    parent: Option<&str>,
    name: &str,
    params: &[(&str, &str, bool)],
    returns: Option<&str>,
) -> Symbol {
    let kind = if parent.is_some() {
        Kind::Method
    } else {
        Kind::Function
    };
    let mut s = member(parent, name, kind);
    let keys: Vec<&str> = params.iter().map(|(_, ty, _)| *ty).collect();
    s.id = format!("{}({})", s.id, keys.join(","));
    s.signature = Some(Signature {
        params: params
            .iter()
            .map(|(n, ty, optional)| Param {
                name: n.to_string(),
                kind: ModelParamKind::Positional,
                ty: Some(TypeRef::text(*ty)),
                optional: *optional,
                default: None,
            })
            .collect(),
        returns: returns.map(TypeRef::text),
        throws: vec![],
    });
    s
}

pub fn property(parent: &str, name: &str, optional: bool, readonly: bool) -> Symbol {
    let mut s = member(Some(parent), name, Kind::Property);
    if optional {
        s.modifiers.push("optional".into());
    }
    if readonly {
        s.modifiers.push("readonly".into());
    }
    s
}

/// A callable whose first parameter has the given default value.
pub fn with_default(mut s: Symbol, default: &str) -> Symbol {
    s.signature.as_mut().unwrap().params[0].default = Some(default.into());
    s
}

pub fn client(send: Symbol) -> Snapshot {
    snapshot(vec![class("Client"), send])
}
