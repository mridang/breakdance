//! Builds the common fields of a symbol: visibility, modifiers, location and inheritance links.

use super::*;

impl<'a> Ctx<'a> {
    pub(crate) fn base(
        &self,
        id: String,
        kind: Kind,
        name: &str,
        parent: Option<&str>,
        node: &Value,
        sig: Option<&Value>,
    ) -> Symbol {
        let mut s = Symbol::new(id, kind, name);
        s.parent = parent.map(String::from);
        let f = |k: &str| flag(node, k) || sig.is_some_and(|x| flag(x, k));
        s.visibility = if f("isPrivate") {
            Visibility::Private
        } else if f("isProtected") {
            Visibility::Protected
        } else {
            Visibility::Public
        };
        for (fl, m) in [
            ("isStatic", "static"),
            ("isAbstract", "abstract"),
            ("isReadonly", "readonly"),
            ("isOptional", "optional"),
        ] {
            if f(fl) {
                s.modifiers.push(m.into());
            }
        }
        if kind == Kind::Enum && f("isConst") {
            s.modifiers.push("const".into());
        }
        if let Some(file) = node
            .get("sources")
            .and_then(|x| x.get(0))
            .and_then(|x| st(x, "fileName"))
        {
            s.ext.insert("file".into(), json!(file));
        }
        let src = [Some(node), sig]
            .into_iter()
            .flatten()
            .filter_map(|n| n.get("sources").and_then(|x| x.get(0)))
            .find(|x| st(x, "fileName").is_some());
        if let Some(src) = src {
            let line = src.get("line").and_then(Value::as_u64).unwrap_or(0);
            s.location = Some(Location {
                file: self.repo_path(st(src, "fileName").unwrap_or("")),
                line: u32::try_from(line).unwrap_or(0),
            });
        }
        for (key, ext) in [
            ("inheritedFrom", "inherited_from"),
            ("overwrites", "overwrites"),
            ("implementationOf", "implementation_of"),
        ] {
            if let Some(l) = sig.and_then(|x| x.get(key)).or_else(|| node.get(key)) {
                s.ext.insert(ext.into(), json!(self.label(l)));
            }
        }
        if let Some(by) = node.get("extendedBy") {
            let names: Vec<String> = by
                .as_array()
                .map(|a| a.iter().map(|x| self.label(x)).collect())
                .unwrap_or_default();
            s.ext.insert("extended_by".into(), json!(names));
        }
        s
    }
}
