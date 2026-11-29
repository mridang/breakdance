//! Converts TypeDoc type nodes to shared type references, with unknown nodes reported.

use super::*;

impl<'a> Ctx<'a> {
    pub(crate) fn tr(&mut self, v: &Value) -> TypeRef {
        let mut bad = vec![];
        scan_unknown(v, &mut bad);
        for t in bad {
            self.unresolved.push(Unresolved {
                symbol: self.cur.clone(),
                reason: format!("unknown TypeDoc type node `{t}`"),
            });
        }
        self.tr_inner(v)
    }

    pub(crate) fn tr_inner(&self, v: &Value) -> TypeRef {
        let mut t = TypeRef::text(tt(v));
        let kids = |k: &str| {
            list(v, k)
                .iter()
                .map(|x| self.tr_inner(x))
                .collect::<Vec<_>>()
        };
        match st(v, "type").unwrap_or("") {
            "intrinsic" | "literal" => t.origin = Origin::Builtin,
            "reference" => {
                (t.origin, t.target) = self.origin(v);
                t.args = kids("typeArguments");
            }
            "array" => {
                t.origin = Origin::Builtin;
                t.args = v
                    .get("elementType")
                    .map(|e| vec![self.tr_inner(e)])
                    .unwrap_or_default();
            }
            "union" => {
                t.args = kids("types");
                if list(v, "types").iter().any(|m| {
                    matches!(
                        (st(m, "type"), st(m, "name")),
                        (Some("intrinsic"), Some("null" | "undefined"))
                    )
                }) {
                    t.nullable = Some(true);
                }
            }
            "intersection" => t.args = kids("types"),
            "tuple" => {
                t.args = list(v, "elements")
                    .iter()
                    .map(|e| self.tr_inner(e.get("element").unwrap_or(e)))
                    .collect();
            }
            _ => {}
        }
        t
    }
}
