//! Rustdoc HTML conversion of fields.

use super::*;
use crate::model::{Kind, Symbol, Visibility};
use scraper::ElementRef;

/// Struct and union fields: `span#structfield.NAME` with the field's `name: Type` in a `code`.
pub(crate) fn fields(doc: &ElementRef, sc: &Scope, path: &str, out: &mut Acc) {
    for s in doc.select(&sel("span.structfield")) {
        let fname = attr_of(&s, "id")
            .strip_prefix("structfield.")
            .unwrap_or("")
            .to_string();
        let Some(code) = s.select(&sel("code")).next() else {
            continue;
        };
        let text = collapse_whitespace(&raw_text(code, skip_chrome));
        let ty = split_colon(&text).map_or(text.clone(), |(_, t)| t);
        let mut f = Symbol::new(format!("{path}.{fname}"), Kind::Field, fname);
        f.parent = Some(path.to_string());
        f.visibility = Visibility::Public;
        f.ty = Some(type_ref(&ty, sc));
        f.docs = docs_of(s);
        f.deprecated = dep_of(s);
        out.symbols.push(f);
    }
}
