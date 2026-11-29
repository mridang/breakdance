//! Builds the type reference of an annotation: its text, its arguments and its origin.

use super::*;

impl<'a> Ctx<'a> {
    /// Build a `TypeRef` from an annotation (expression tree or plain string).
    pub(super) fn type_ref(&mut self, scope: &str, e: &Value) -> Option<TypeRef> {
        if e.is_null() {
            return None;
        }
        if let Some(s) = e.as_str() {
            let t = if is_quoted(s) {
                unquote(s)
            } else {
                s.trim().to_string()
            };
            let head: String = t
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
                .collect();
            let mut r = TypeRef::text(t.clone());
            if !head.is_empty() && (head.len() == t.len() || t[head.len()..].starts_with('[')) {
                if head == t && self.is_type_var(scope, &head) {
                    r.origin = Origin::TypeParam;
                } else {
                    let (o, tg) = self.origin_of(scope, &head);
                    r.origin = o;
                    r.target = tg;
                }
            }
            if t == "None"
                || t.starts_with("Optional[")
                || t.contains("| None")
                || t.contains("None |")
            {
                r.nullable = Some(true);
            }
            return Some(r);
        }
        let cls = e.get("cls").and_then(Value::as_str).unwrap_or("");
        let text = self.text(e);
        let mut r = TypeRef::text(text.clone());
        match cls {
            "ExprName" | "ExprAttribute" => {
                if cls == "ExprName" && self.is_type_var(scope, &text) {
                    r.origin = Origin::TypeParam;
                } else {
                    let (o, tg) = self.origin_of(scope, &text);
                    r.origin = o;
                    r.target = tg;
                }
                if text == "None" {
                    r.nullable = Some(true);
                }
            }
            "ExprSubscript" => {
                let left = &e["left"];
                let lt = self.text(left);
                let (o, tg) = self.origin_of(scope, &lt);
                r.origin = o;
                r.target = tg;
                let last = last_seg(&lt).to_string();
                if last != "Literal" {
                    let s = &e["slice"];
                    let elems: Vec<Value> =
                        if s.get("cls").and_then(Value::as_str) == Some("ExprTuple") {
                            s["elements"].as_array().cloned().unwrap_or_default()
                        } else {
                            vec![s.clone()]
                        };
                    for el in &elems {
                        if let Some(t) = self.type_ref(scope, el) {
                            r.args.push(t);
                        }
                    }
                }
                match last.as_str() {
                    "Optional" => r.nullable = Some(true),
                    "Union" if r.args.iter().any(|a| a.text == "None") => r.nullable = Some(true),
                    _ => {}
                }
            }
            "ExprBinOp" if e["operator"].as_str() == Some("|") => {
                let mut flat = Vec::new();
                flatten_union(e, &mut flat);
                for el in &flat {
                    if let Some(t) = self.type_ref(scope, el) {
                        r.args.push(t);
                    }
                }
                if r.args.iter().any(|a| a.text == "None") {
                    r.nullable = Some(true);
                }
            }
            _ => {}
        }
        Some(r)
    }
}
