//! Renders a Griffe expression tree to the text of an annotation or default, one node at a time.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn text(&mut self, e: &Value) -> String {
        match e {
            Value::Null => String::new(),
            Value::String(s) => s.clone(),
            Value::Object(o) => {
                let cls = o.get("cls").and_then(Value::as_str).unwrap_or("");
                let g = |k: &str| o.get(k).cloned().unwrap_or(Value::Null);
                match cls {
                    "ExprName" => g("name").as_str().unwrap_or("").to_string(),
                    "ExprAttribute" => {
                        let vals = g("values");
                        let parts: Vec<String> = vals
                            .as_array()
                            .map(|a| a.iter().map(|v| self.text(v)).collect())
                            .unwrap_or_default();
                        parts.join(".")
                    }
                    "ExprSubscript" => {
                        let l = self.text(&g("left"));
                        let s = g("slice");
                        let inner = self.slice_text(&s);
                        format!("{l}[{inner}]")
                    }
                    _ => self.container_text(cls, o),
                }
            }
            other => other.to_string(),
        }
    }

    pub(super) fn list_text(&mut self, v: &Value) -> String {
        let parts: Vec<String> = v
            .as_array()
            .map(|a| a.iter().map(|x| self.text(x)).collect())
            .unwrap_or_default();
        parts.join(", ")
    }
    pub(super) fn slice_text(&mut self, s: &Value) -> String {
        if s.get("cls").and_then(Value::as_str) == Some("ExprTuple") {
            self.list_text(&s["elements"])
        } else {
            self.text(s)
        }
    }
}
