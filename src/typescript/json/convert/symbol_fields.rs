//! Copies raw TypeDoc fields, comments and default values onto a symbol.

use super::*;

impl<'a> Ctx<'a> {
    /// Keep every raw TypeDoc field of `node` (except `children`, which become symbols) in
    /// `ext` under its TypeDoc name. With `sig`, only that signature is kept from `signatures`.
    pub(crate) fn raw(s: &mut Symbol, node: &Value, sig: Option<&Value>) {
        let Some(m) = node.as_object() else { return };
        let vis: Vec<&str> = [
            ("isPrivate", "private"),
            ("isProtected", "protected"),
            ("isPublic", "public"),
        ]
        .iter()
        .filter(|(f, _)| flag(node, f))
        .map(|(_, n)| *n)
        .collect();
        if !vis.is_empty() {
            s.ext.insert("flag_visibility".into(), json!(vis));
        }
        for (k, v) in m {
            if k == "children" || (k == "signatures" && sig.is_some()) {
                continue;
            }
            s.ext.entry(k.clone()).or_insert_with(|| v.clone());
        }
        if let Some(sg) = sig {
            s.ext.insert("signatures".into(), json!([sg]));
        }
    }

    pub(crate) fn comment(&self, s: &mut Symbol, c: Option<&Value>) {
        let Some(c) = c else { return };
        let docs = comment_text(c.get("summary").unwrap_or(&Value::Null));
        if !docs.is_empty() {
            s.docs = Some(docs);
        }
        let mut tags = serde_json::Map::new();
        for b in list(c, "blockTags") {
            let tag = st(b, "tag").unwrap_or("");
            let text = comment_text(b.get("content").unwrap_or(&Value::Null));
            if tag == "@deprecated" {
                s.deprecated = Some(Deprecation {
                    message: (!text.is_empty()).then_some(text),
                    since: None,
                    for_removal: false,
                });
            } else {
                tags.insert(tag.to_string(), json!(text));
            }
        }
        if !tags.is_empty() {
            s.ext.insert("tags".into(), Value::Object(tags));
        }
        for m in list(c, "modifierTags").iter().filter_map(Value::as_str) {
            if m == "@internal" {
                s.internal = true;
            }
            if !s.annotations.iter().any(|a| a == m) {
                s.annotations.push(m.to_string());
            }
        }
    }

    pub(crate) fn set_value(&self, s: &mut Symbol, node: &Value) {
        match st(node, "defaultValue") {
            Some("...") => {
                s.ext.insert("value_elided".into(), json!(true));
            }
            Some(v) => s.value = Some(v.to_string()),
            None => {}
        }
    }
}
