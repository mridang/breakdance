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
