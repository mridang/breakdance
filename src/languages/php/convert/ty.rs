//! The native type of an input type node, as a [`TypeRef`].

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::input::Ty;
use crate::model::*;

impl Ty {
    /// The native type, resolved in the namespace `ns` it is declared in.
    pub(crate) fn native(&self, ctx: &Ctx, ns: &str) -> TypeRef {
        ctx.type_ref(&self.text, true, ns, Some(self.nullable))
    }
}
