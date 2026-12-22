//! Symbol builders the Java rule tests share: the container, members and their types.

use super::support::sym;

pub const C: &str = "p.C";

pub fn container(vis: &str) -> serde_json::Value {
    sym(C, "class", vis, None, &[])
}

pub fn method(id: &str, vis: &str, mods: &[&str]) -> serde_json::Value {
    sym(id, "method", vis, Some(C), mods)
}

pub fn with_type(mut symbol: serde_json::Value, text: &str) -> serde_json::Value {
    symbol["ty"] = ty_json(text);
    symbol
}

pub fn with_returns(mut symbol: serde_json::Value, text: &str) -> serde_json::Value {
    symbol["signature"] = serde_json::json!({
        "params": [],
        "returns": ty_json(text),
        "throws": [],
    });
    symbol
}

pub fn with_value(mut symbol: serde_json::Value, value: &str) -> serde_json::Value {
    symbol["value"] = serde_json::json!(value);
    symbol
}

pub fn ty_json(text: &str) -> serde_json::Value {
    serde_json::json!({
        "text": text, "origin": "unknown", "target": null, "args": [], "nullable": null
    })
}

/// Gives the container a superclass `p.B`, so its members are inherited.
pub fn with_base(mut class: serde_json::Value) -> serde_json::Value {
    class["supertypes"] = serde_json::json!([{
        "relation": "extends",
        "ty": {"text": "p.B", "origin": "internal", "target": "p.B", "args": [], "nullable": null}
    }]);
    class
}

pub fn class(id: &str, vis: &str, mods: &[&str]) -> serde_json::Value {
    sym(id, "class", vis, None, mods)
}

/// The symbol with a signature: its parameter types, its result and its thrown exceptions.
pub fn with_signature(
    mut symbol: serde_json::Value,
    params: &[&str],
    returns: Option<&str>,
    throws: &[&str],
) -> serde_json::Value {
    let params: Vec<_> = params
        .iter()
        .enumerate()
        .map(|(at, t)| {
            serde_json::json!({
                "name": format!("a{at}"), "kind": "positional", "ty": ty_json(t),
                "optional": false, "default": null
            })
        })
        .collect();
    symbol["signature"] = serde_json::json!({
        "params": params,
        "returns": returns.map(ty_json),
        "throws": throws.iter().map(|t| ty_json(t)).collect::<Vec<_>>(),
    });
    symbol
}

/// The symbol with type parameters, each a name and its bounds.
pub fn with_generics(
    mut symbol: serde_json::Value,
    params: &[(&str, &[&str])],
) -> serde_json::Value {
    symbol["type_params"] = params
        .iter()
        .map(|(name, bounds)| {
            serde_json::json!({
                "name": name,
                "bounds": bounds.iter().map(|b| ty_json(b)).collect::<Vec<_>>(),
                "variance": null, "default": null
            })
        })
        .collect();
    symbol
}
