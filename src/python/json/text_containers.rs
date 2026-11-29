//! Renders the container and call expressions: tuples, lists, dicts, calls and keyword arguments.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn container_text(
        &mut self,
        cls: &str,
        o: &serde_json::Map<String, Value>,
    ) -> String {
        let g = |k: &str| o.get(k).cloned().unwrap_or(Value::Null);
        match cls {
            "ExprTuple" => {
                let inner = self.list_text(&g("elements"));
                if g("implicit").as_bool().unwrap_or(false) {
                    inner
                } else {
                    format!("({inner})")
                }
            }
            "ExprList" => format!("[{}]", self.list_text(&g("elements"))),
            "ExprSet" => format!("{{{}}}", self.list_text(&g("elements"))),
            "ExprDict" => {
                let keys = g("keys");
                let vals = g("values");
                let mut parts = Vec::new();
                if let (Some(k), Some(v)) = (keys.as_array(), vals.as_array()) {
                    for (kk, vv) in k.iter().zip(v) {
                        if kk.is_null() {
                            parts.push(format!("**{}", self.text(vv)));
                        } else {
                            parts.push(format!("{}: {}", self.text(kk), self.text(vv)));
                        }
                    }
                }
                format!("{{{}}}", parts.join(", "))
            }
            "ExprCall" => {
                let f = self.text(&g("function"));
                format!("{f}({})", self.list_text(&g("arguments")))
            }
            "ExprKeyword" => {
                format!(
                    "{}={}",
                    g("name").as_str().unwrap_or(""),
                    self.text(&g("value"))
                )
            }
            "ExprVarPositional" => format!("*{}", self.text(&g("value"))),
            "ExprVarKeyword" => format!("**{}", self.text(&g("value"))),
            _ => self.operator_text(cls, o),
        }
    }
}
