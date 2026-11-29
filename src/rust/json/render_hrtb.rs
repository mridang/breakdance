//! Rustdoc JSON conversion of render_hrtb, render_path, render_args.

use serde_json::Value;

use super::*;

impl Ctx<'_> {
    pub(crate) fn render_hrtb(&self, params: &Value) -> String {
        let names: Vec<&str> = params
            .as_array()
            .map(|a| a.iter().map(|p| st(&p["name"])).collect())
            .unwrap_or_default();
        if names.is_empty() {
            String::new()
        } else {
            format!("for<{}> ", names.join(", "))
        }
    }

    pub(crate) fn render_path(&self, p: &Value) -> String {
        let name = st(&p["path"]).replace("$crate::", "");
        format!("{name}{}", self.render_args(&p["args"]))
    }

    pub(crate) fn render_args(&self, a: &Value) -> String {
        let Some((k, v)) = tagged(a) else {
            return String::new();
        };
        match k {
            "angle_bracketed" => {
                let mut parts: Vec<String> = v["args"]
                    .as_array()
                    .map(|x| x.iter().map(|g| self.render_generic_arg(g)).collect())
                    .unwrap_or_default();
                if let Some(cs) = v["constraints"].as_array() {
                    for c in cs {
                        let mut s = format!("{}{}", st(&c["name"]), self.render_args(&c["args"]));
                        match tagged(&c["binding"]) {
                            Some(("equality", t)) => {
                                s.push_str(" = ");
                                s.push_str(&self.render_term(t));
                            }
                            Some(("constraint", b)) => {
                                s.push_str(": ");
                                s.push_str(&self.render_bounds(b));
                            }
                            _ => {}
                        }
                        parts.push(s);
                    }
                }
                if parts.is_empty() {
                    String::new()
                } else {
                    format!("<{}>", parts.join(", "))
                }
            }
            "parenthesized" => {
                let inputs: Vec<String> = v["inputs"]
                    .as_array()
                    .map(|x| x.iter().map(|t| self.render_type(t)).collect())
                    .unwrap_or_default();
                let mut s = format!("({})", inputs.join(", "));
                if !v["output"].is_null() {
                    s.push_str(&format!(" -> {}", self.render_type(&v["output"])));
                }
                s
            }
            _ => "(..)".into(),
        }
    }
}
