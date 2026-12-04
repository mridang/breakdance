//! One tag of a docblock, such as `@param`, with the text after its name.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::scope::Scope;
use crate::model::*;

/// One tag of a docblock: its name and the text after the name.
pub(crate) struct DocTag {
    pub(crate) name: String,
    pub(crate) body: String,
}

impl DocTag {
    /// Takes the leading type token of a tag body (balanced brackets) and the remainder after it.
    pub(crate) fn split_type(body: &str) -> (String, String) {
        let mut depth = 0i32;
        let mut end = body.len();
        for (i, ch) in body.char_indices() {
            match ch {
                '<' | '(' | '{' | '[' => depth += 1,
                '>' | ')' | '}' | ']' => depth -= 1,
                c if c.is_whitespace() && depth == 0 => {
                    end = i;
                    break;
                }
                _ => {}
            }
        }
        (body[..end].to_string(), body[end..].trim().to_string())
    }

    /// The type this tag gives, as a [`TypeRef`] marked against the type parameters in `scope`.
    /// `None` when the body has no type, or starts with a `$variable` instead of one.
    pub(crate) fn doc_type(&self, ctx: &Ctx, ns: &str, scope: &Scope) -> Option<TypeRef> {
        let (ty, _) = Self::split_type(&self.body);
        if ty.is_empty() || ty.starts_with('$') {
            return None;
        }
        let mut t = ctx.type_ref(&ty, false, ns, None);
        scope.mark(&mut t);
        Some(t)
    }
}
