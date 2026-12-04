//! Rustdoc HTML conversion of assoc.

use super::*;
use crate::model::{Kind, Symbol, Visibility};
use scraper::ElementRef;
use serde_json::json;

/// An associated item (method, function, type or constant) of an impl or a trait. `ext` is
/// the impl's `(for, generics, where)` for impl members; `provided` marks a trait's default.
pub(crate) fn assoc(
    m: ElementRef,
    sc: &Scope,
    path: &str,
    ext: Option<(&str, &str, &str)>,
    provided: bool,
    out: &mut Acc,
) {
    let mid = attr_of(&m, "id");
    let name_part = mid
        .split_once('.')
        .map_or(mid.as_str(), |x| x.1)
        .to_string();
    let Some(h4) = m.select(&sel("h4.code-header")).next() else {
        return;
    };
    let text = collapse_whitespace(&raw_text(h4, skip_where));
    let wheres = where_of(h4);
    let owner = format!("{path}::{name_part}");
    let mut s = if mid.starts_with("associatedtype.") {
        assoc_type(&text, path, sc)
    } else if mid.starts_with("associatedconstant.") {
        assoc_const(&text, path, sc)
    } else {
        let Some(c) = callable(&text) else {
            out.gap(&owner, "member signature not parsed");
            return;
        };
        let msc = sc.with(
            &c.generics
                .iter()
                .map(|g| g.name.clone())
                .collect::<Vec<_>>(),
        );
        let mut s = Symbol::new(
            format!("{path}::{}", c.name),
            Kind::Function,
            c.name.clone(),
        );
        apply_callable(&mut s, &c, &msc);
        set_generics(&mut s, &c.generics, &wheres, &msc);
        s
    };
    s.parent = Some(path.to_string());
    s.visibility = Visibility::Public;
    if provided {
        s.modifiers.push("default".into());
    }
    if let Some((for_, gens, wh)) = ext {
        s.ext.insert("impl_for".into(), json!(for_));
        if !gens.is_empty() {
            s.ext.insert("impl_generics".into(), json!(gens));
        }
        if !wh.is_empty() {
            s.ext.insert("impl_where".into(), json!(wh));
        }
    }
    s.docs = docs_of(m);
    s.deprecated = dep_of(m);
    out.symbols.push(s);
}
