//! Rustdoc JSON conversion of the `render_dyn_trait` type.

use serde_json::Value;

use super::*;

impl Ctx<'_> {
    /// Fills the symbol of a `dyn_trait` item.
    pub(crate) fn render_dyn_trait(&self, v: &Value) -> String {
        let mut parts: Vec<String> = v["traits"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|p| {
                        format!(
                            "{}{}",
                            self.render_hrtb(&p["generic_params"]),
                            self.render_path(&p["trait"])
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        if let Some(l) = v["lifetime"].as_str() {
            parts.push(l.to_string());
        }
        format!("dyn {}", parts.join(" + "))
    }

    /// Fills the symbol of a `function_pointer` item.
    pub(crate) fn render_function_pointer(&self, v: &Value) -> String {
        let mut s = self.render_hrtb(&v["generic_params"]);
        let h = &v["header"];
        if h["is_unsafe"].as_bool() == Some(true) {
            s.push_str("unsafe ");
        }
        let abi = abi_name(&h["abi"]);
        if abi != "rust" {
            s.push_str(&format!("extern \"{abi}\" "));
        }
        let sig = &v["sig"];
        let mut inputs: Vec<String> = sig["inputs"]
            .as_array()
            .map(|a| a.iter().map(|p| self.render_type(&p[1])).collect())
            .unwrap_or_default();
        if sig["is_c_variadic"].as_bool() == Some(true) {
            inputs.push("...".into());
        }
        s.push_str(&format!("fn({})", inputs.join(", ")));
        if !sig["output"].is_null() {
            s.push_str(&format!(" -> {}", self.render_type(&sig["output"])));
        }
        s
    }
}
