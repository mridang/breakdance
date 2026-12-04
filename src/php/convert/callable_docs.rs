//! The docblock tags of one callable: `@param` types, `@return` and `@throws`.

use crate::model::*;
use crate::php::convert::base::*;
use crate::php::convert::ctx::*;
use crate::php::convert::ext::*;
use crate::php::convert::marks::*;
use crate::php::convert::text::*;
use serde_json::Value;
use std::collections::BTreeMap;

/// Reads the callable's docblock: `@param` types are returned keyed by parameter name, `@return`
/// goes into `ext` on `s`, and `@throws` types are returned without duplicates. The docblock types
/// are marked against the type parameters in `scope`.
pub(crate) fn doc_tags(
    ctx: &Ctx,
    s: &mut Symbol,
    d: &DocInfo,
    ns: &str,
    scope: &[String],
) -> (BTreeMap<String, Value>, Vec<TypeRef>) {
    let mut param_docs = BTreeMap::new();
    let mut throws: Vec<TypeRef> = vec![];
    if let Some(doc) = &d.doc {
        for t in &doc.tags {
            match t.name.as_str() {
                "param" => {
                    let (ty, rest) = take_type(&t.body);
                    let n = rest
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim_start_matches(['&', '.'])
                        .trim_start_matches('$');
                    if !n.is_empty() && !ty.starts_with('$') {
                        let mut tr = ctx.type_ref(&ty, false, ns, None);
                        mark_ref(&mut tr, scope);
                        if let Ok(v) = serde_json::to_value(tr) {
                            param_docs.insert(n.to_string(), v);
                        }
                    }
                }
                "return" => {
                    if let Some(v) = doc_type_ext(ctx, &t.body, ns, scope) {
                        s.ext.insert("return_doc_type".into(), v);
                    }
                }
                "throws" => {
                    let (ty, _) = take_type(&t.body);
                    if !ty.is_empty() {
                        let tr = ctx.type_ref(&ty, false, ns, Some(false));
                        if !throws.iter().any(|x| x.text == tr.text) {
                            throws.push(tr);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    (param_docs, throws)
}
