//! The docblock tags of one callable: `@param` types, `@return` and `@throws`.

use super::base::*;
use super::ctx::*;
use super::ext::*;
use super::text::*;
use crate::model::*;
use serde_json::Value;
use std::collections::BTreeMap;

/// Reads the callable's docblock: `@param` types are returned keyed by parameter name, `@return`
/// goes into `ext` on `s`, and `@throws` types are returned without duplicates.
pub(crate) fn doc_tags(
    ctx: &Ctx,
    s: &mut Symbol,
    d: &DocInfo,
    ns: &str,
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
                    if !n.is_empty()
                        && !ty.starts_with('$')
                        && let Ok(v) = serde_json::to_value(ctx.type_ref(&ty, false, ns, None))
                    {
                        param_docs.insert(n.to_string(), v);
                    }
                }
                "return" => {
                    if let Some(v) = doc_type_ext(ctx, &t.body, ns) {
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
