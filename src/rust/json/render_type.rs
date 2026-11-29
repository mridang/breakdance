//! Rustdoc JSON conversion of render_type.

use serde_json::Value;

use super::*;

impl Ctx<'_> {
    pub(crate) fn render_type(&self, ty: &Value) -> String {
        if let Some(s) = ty.as_str() {
            return if s == "infer" { "_".into() } else { s.into() };
        }
        let Some((k, v)) = tagged(ty) else {
            return self.unknown("type", ty);
        };
        match k {
            "primitive" | "generic" => st(v).to_string(),
            "resolved_path" => self.render_path(v),
            "borrowed_ref" => {
                let mut s = String::from("&");
                if let Some(l) = v["lifetime"].as_str() {
                    s.push_str(l);
                    s.push(' ');
                }
                if v["is_mutable"].as_bool() == Some(true) {
                    s.push_str("mut ");
                }
                s + &self.render_type(&v["type"])
            }
            "array" => format!("[{}; {}]", self.render_type(&v["type"]), st(&v["len"])),
            "slice" => format!("[{}]", self.render_type(v)),
            "tuple" => {
                let items: Vec<String> = v
                    .as_array()
                    .map(|a| a.iter().map(|t| self.render_type(t)).collect())
                    .unwrap_or_default();
                if items.len() == 1 {
                    format!("({},)", items[0])
                } else {
                    format!("({})", items.join(", "))
                }
            }
            "raw_pointer" => format!(
                "*{} {}",
                if v["is_mutable"].as_bool() == Some(true) {
                    "mut"
                } else {
                    "const"
                },
                self.render_type(&v["type"])
            ),
            "impl_trait" => format!("impl {}", self.render_bounds(v)),
            "dyn_trait" => self.render_dyn_trait(v),
            "function_pointer" => self.render_function_pointer(v),
            "qualified_path" => {
                let me = self.render_type(&v["self_type"]);
                let args = self.render_args(&v["args"]);
                if v["trait"].is_null() {
                    format!("<{me}>::{}{args}", st(&v["name"]))
                } else {
                    format!(
                        "<{me} as {}>::{}{args}",
                        self.render_path(&v["trait"]),
                        st(&v["name"])
                    )
                }
            }
            "pat" => self.render_type(&v["type"]),
            other => self.unknown(other, ty),
        }
    }
}
