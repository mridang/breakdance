//! The docblock tags of one callable: the `@param` types, the `@return` type and the `@throws`
//! types.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::doc::Doc;
use crate::languages::php::convert::doc_tag::DocTag;
use crate::languages::php::convert::scope::Scope;
use crate::model::*;
use std::collections::BTreeMap;

/// What a callable's docblock says beyond its native signature.
#[derive(Default)]
pub(crate) struct MethodDocs {
    /// The docblock type of each parameter, keyed by parameter name.
    pub(crate) param_types: BTreeMap<String, TypeRef>,
    /// The docblock return type, the last `@return` that has a type.
    pub(crate) return_type: Option<TypeRef>,
    /// The thrown types, without duplicates.
    pub(crate) throws: Vec<TypeRef>,
}

impl MethodDocs {
    /// Reads the tags of a callable's docblock. The docblock types are marked against `scope`.
    pub(crate) fn read(ctx: &Ctx, doc: Option<&Doc>, ns: &str, scope: &Scope) -> Self {
        let mut docs = MethodDocs::default();
        let Some(doc) = doc else {
            return docs;
        };
        for t in &doc.tags {
            match t.name.as_str() {
                "param" => docs.add_param(ctx, t, ns, scope),
                "return" => {
                    if let Some(ty) = t.doc_type(ctx, ns, scope) {
                        docs.return_type = Some(ty);
                    }
                }
                "throws" => docs.add_throws(ctx, t, ns),
                _ => {}
            }
        }
        docs
    }

    /// Records the type of a `@param` tag under its parameter name. A `$variable` type, or a tag
    /// with no name, gives nothing.
    fn add_param(&mut self, ctx: &Ctx, tag: &DocTag, ns: &str, scope: &Scope) {
        let (ty, rest) = DocTag::split_type(&tag.body);
        let name = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_start_matches(['&', '.'])
            .trim_start_matches('$');
        if !name.is_empty() && !ty.starts_with('$') {
            let mut t = ctx.type_ref(&ty, false, ns, None);
            scope.mark(&mut t);
            self.param_types.insert(name.to_string(), t);
        }
    }

    /// Records the type of a `@throws` tag unless the same type is already listed.
    fn add_throws(&mut self, ctx: &Ctx, tag: &DocTag, ns: &str) {
        let (ty, _) = DocTag::split_type(&tag.body);
        if !ty.is_empty() {
            let t = ctx.type_ref(&ty, false, ns, Some(false));
            if !self.throws.iter().any(|x| x.text == t.text) {
                self.throws.push(t);
            }
        }
    }
}
