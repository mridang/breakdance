//! Labels for referenced symbols and the origin of a type reference.

use super::*;

impl<'a> Ctx<'a> {
    pub(crate) fn label(&self, v: &Value) -> String {
        if let Some(t) = v.get("target").and_then(Value::as_i64)
            && let Some(id) = self.sig.get(&t).or_else(|| self.refl.get(&t))
        {
            return id.clone();
        }
        name_of(v).to_string()
    }

    pub(crate) fn origin(&self, v: &Value) -> (Origin, Option<String>) {
        if v.get("refersToTypeParameter")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return (Origin::TypeParam, None);
        }
        match v.get("target") {
            Some(Value::Number(n)) => {
                if let Some(id) = n.as_i64().and_then(|i| self.refl.get(&i)) {
                    return (Origin::Internal, Some(id.clone()));
                }
            }
            Some(Value::Object(o)) => {
                let pkg = o.get("packageName").and_then(Value::as_str).unwrap_or("");
                let path = o.get("packagePath").and_then(Value::as_str).unwrap_or("");
                let q = o.get("qualifiedName").and_then(Value::as_str).unwrap_or("");
                if pkg == "typescript" || path.starts_with("lib/lib.") {
                    return (Origin::Builtin, None);
                }
                if pkg == self.package {
                    return (Origin::Internal, self.paths.get(q).cloned());
                }
                if !pkg.is_empty() {
                    return (Origin::External, None);
                }
                if !path.is_empty() && !path.contains("node_modules") {
                    return (Origin::Internal, None);
                }
            }
            _ => {}
        }
        match st(v, "package") {
            Some("typescript") => (Origin::Builtin, None),
            Some(p) if p == self.package => (Origin::Internal, None),
            Some(_) => (Origin::External, None),
            None if matches!(v.get("target"), Some(Value::Number(n)) if n.as_i64().is_some_and(|i| i >= 0)) => {
                (Origin::Internal, None)
            }
            None => (Origin::Unknown, None),
        }
    }
}
