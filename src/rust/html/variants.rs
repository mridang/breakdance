//! Rustdoc HTML conversion of variants.

use super::*;
use crate::model::{Kind, Symbol, Visibility};
use scraper::ElementRef;
use serde_json::json;

/// Enum variants (`section.variant`), their tuple fields (from the heading) and struct fields
/// (`div.sub-variant` blocks).
pub(crate) fn variants(doc: &ElementRef, sc: &Scope, path: &str, out: &mut Acc) {
    for v in doc.select(&sel("section.variant")) {
        let vname = attr_of(&v, "id")
            .strip_prefix("variant.")
            .unwrap_or("")
            .to_string();
        let head = v
            .select(&sel("h3.code-header"))
            .next()
            .map(|h| collapse_whitespace(&raw_text(h, skip_chrome)))
            .unwrap_or_default();
        let id = format!("{path}::{vname}");
        let mut s = Symbol::new(id.clone(), Kind::EnumCase, vname);
        s.parent = Some(path.to_string());
        s.visibility = Visibility::Public;
        s.docs = docs_of(v);
        if let Some(i) = find_top(&head, " = ") {
            s.value = Some(head[i + 3..].trim().to_string());
        }
        if let Some(open) = head.find('(')
            && let Some(close) = matching(&head, open)
        {
            let mut stripped = vec![];
            for (i, ty) in split_top(&head[open + 1..close], ',').iter().enumerate() {
                if ty == "_" {
                    stripped.push(i);
                    continue;
                }
                let mut f = Symbol::new(format!("{id}.{i}"), Kind::Field, i.to_string());
                f.parent = Some(id.clone());
                f.visibility = Visibility::Public;
                f.ty = Some(type_ref(ty, sc));
                out.symbols.push(f);
            }
            if !stripped.is_empty() {
                s.ext.insert("has_stripped_fields".into(), json!(true));
                s.ext.insert("stripped_positions".into(), json!(stripped));
            }
        }
        out.symbols.push(s);
    }
    for block in doc.select(&sel("div.sub-variant")) {
        let bid = attr_of(&block, "id");
        let Some(vname) = bid
            .strip_prefix("variant.")
            .and_then(|x| x.strip_suffix(".fields"))
        else {
            continue;
        };
        let id = format!("{path}::{vname}");
        for code in block.select(&sel(".sub-variant-field code")) {
            let text = collapse_whitespace(&raw_text(code, skip_chrome));
            if let Some((name, ty)) = split_colon(&text) {
                let mut f = Symbol::new(format!("{id}.{name}"), Kind::Field, name);
                f.parent = Some(id.clone());
                f.visibility = Visibility::Public;
                f.ty = Some(type_ref(&ty, sc));
                out.symbols.push(f);
            }
        }
    }
}
