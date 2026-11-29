//! Rustdoc JSON conversion of render_term, render_generic_arg, render_bound, render_bounds.

use serde_json::Value;

use super::*;

impl Ctx<'_> {
    pub(crate) fn render_term(&self, t: &Value) -> String {
        match tagged(t) {
            Some(("type", ty)) => self.render_type(ty),
            Some(("constant", c)) => st(&c["expr"]).to_string(),
            _ => self.unknown("term", t),
        }
    }

    pub(crate) fn render_generic_arg(&self, g: &Value) -> String {
        if g.as_str() == Some("infer") {
            return "_".into();
        }
        match tagged(g) {
            Some(("lifetime", l)) => st(l).to_string(),
            Some(("type", t)) => self.render_type(t),
            Some(("const", c)) => st(&c["expr"]).to_string(),
            _ => self.unknown("generic arg", g),
        }
    }

    pub(crate) fn render_bound(&self, b: &Value) -> String {
        match tagged(b) {
            Some(("trait_bound", tb)) => {
                let m = match st(&tb["modifier"]) {
                    "maybe" => "?",
                    "maybe_const" => "~const ",
                    _ => "",
                };
                format!(
                    "{}{m}{}",
                    self.render_hrtb(&tb["generic_params"]),
                    self.render_path(&tb["trait"])
                )
            }
            Some(("outlives", l)) => st(l).to_string(),
            Some(("use", u)) => {
                let items: Vec<String> = u
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|x| {
                                x.as_str()
                                    .map(String::from)
                                    .unwrap_or_else(|| x.to_string())
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                format!("use<{}>", items.join(", "))
            }
            _ => self.unknown("bound", b),
        }
    }

    pub(crate) fn render_bounds(&self, bs: &Value) -> String {
        bs.as_array()
            .map(|a| {
                a.iter()
                    .map(|b| self.render_bound(b))
                    .collect::<Vec<_>>()
                    .join(" + ")
            })
            .unwrap_or_default()
    }
}
