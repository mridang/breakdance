//! Reads the PEP 695 type parameters and the decorators of a symbol.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn type_params(&mut self, scope: &str, node: &Value) -> Vec<TypeParam> {
        let Some(arr) = node.get("type_parameters").and_then(Value::as_array) else {
            return vec![];
        };
        arr.iter()
            .map(|p| {
                let name = p["name"].as_str().unwrap_or("").to_string();
                let name = match p["kind"].as_str() {
                    Some("type-var-tuple") => format!("*{name}"),
                    Some("param-spec") => format!("**{name}"),
                    _ => name,
                };
                let mut bounds = Vec::new();
                if let Some(b) = self.type_ref(scope, &p["bound"]) {
                    bounds.push(b);
                }
                if let Some(cs) = p["constraints"].as_array() {
                    for c in cs {
                        if let Some(b) = self.type_ref(scope, c) {
                            bounds.push(b);
                        }
                    }
                }
                TypeParam {
                    name,
                    bounds,
                    variance: None,
                    default: self.type_ref(scope, &p["default"]),
                }
            })
            .collect()
    }
    pub(super) fn decorators(&mut self, node: &Value) -> Vec<Value> {
        node.get("decorators")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|d| d.get("value").cloned().unwrap_or(Value::Null))
                    .collect()
            })
            .unwrap_or_default()
    }
}
