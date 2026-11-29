//! Renders operator and comprehension-like expressions, and records unsupported node kinds.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn operator_text(
        &mut self,
        cls: &str,
        o: &serde_json::Map<String, Value>,
    ) -> String {
        let g = |k: &str| o.get(k).cloned().unwrap_or(Value::Null);
        match cls {
            "ExprLambda" => {
                let names: Vec<String> = g("parameters")
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|p| {
                                p.get("name")
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let body = self.text(&g("body"));
                if names.is_empty() {
                    format!("lambda: {body}")
                } else {
                    format!("lambda {}: {body}", names.join(", "))
                }
            }
            "ExprBinOp" => format!(
                "{} {} {}",
                self.text(&g("left")),
                g("operator").as_str().unwrap_or(""),
                self.text(&g("right"))
            ),
            "ExprBoolOp" => {
                let op = format!(" {} ", g("operator").as_str().unwrap_or(""));
                let parts: Vec<String> = g("values")
                    .as_array()
                    .map(|a| a.iter().map(|v| self.text(v)).collect())
                    .unwrap_or_default();
                parts.join(&op)
            }
            "ExprUnaryOp" => {
                let op = g("operator").as_str().unwrap_or("").to_string();
                let sep = if op == "not" { " " } else { "" };
                format!("{op}{sep}{}", self.text(&g("value")))
            }
            "ExprCompare" => {
                let mut s = self.text(&g("left"));
                let ops = g("operators");
                let cmps = g("comparators");
                if let (Some(o2), Some(c)) = (ops.as_array(), cmps.as_array()) {
                    for (op, c) in o2.iter().zip(c) {
                        s.push_str(&format!(" {} {}", op.as_str().unwrap_or(""), self.text(c)));
                    }
                }
                s
            }
            "ExprIfExp" => format!(
                "{} if {} else {}",
                self.text(&g("body")),
                self.text(&g("test")),
                self.text(&g("orelse"))
            ),
            "ExprNamedExpr" => {
                format!("{} := {}", self.text(&g("target")), self.text(&g("value")))
            }
            "ExprSlice" => format!(
                "{}:{}{}",
                self.text(&g("lower")),
                self.text(&g("upper")),
                if g("step").is_null() {
                    String::new()
                } else {
                    format!(":{}", self.text(&g("step")))
                }
            ),
            "ExprJoinedStr" => {
                let parts: Vec<String> = g("values")
                    .as_array()
                    .map(|a| a.iter().map(|v| self.text(v)).collect())
                    .unwrap_or_default();
                format!("f{}", parts.join(""))
            }
            "ExprFormatted" => format!("{{{}}}", self.text(&g("value"))),
            other => {
                self.unsupported.insert(other.to_string());
                format!("<{other}>")
            }
        }
    }
}
