//! The class constants: visibility, modifiers, native type, value and the docblock type in `ext`.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::declaration::Declaration;
use crate::languages::php::convert::ext::{Ext, Field};
use crate::languages::php::convert::scope::Scope;
use crate::languages::php::input::{Class, ClassConst};
use crate::model::*;

impl ClassConst {
    /// Builds the symbol of this constant of `class`. `scope` holds the class's type parameters.
    pub(crate) fn symbol(&self, ctx: &Ctx, class: &Class, ns: &str, scope: &Scope) -> Symbol {
        let Declaration { symbol: mut s, doc } = Declaration::new(
            format!("{}::{}", class.name, self.name),
            Kind::Constant,
            &self.name,
            Some(&class.name),
            self.doc_comment.as_deref(),
            self.deprecated,
        );
        s.visibility = Visibility::from_php(&self.visibility);
        if self.is_final {
            s.modifiers.push("final".into());
        }
        s.ty = self.ty.as_ref().map(|t| t.native(ctx, ns));
        s.value = Some(self.value.render());
        let mut ext = Ext::default();
        ext.raw(
            &self.visibility,
            self.doc_comment.as_deref(),
            self.ty.as_ref(),
            None,
        );
        ext.flag("final", self.is_final);
        ext.flag("deprecated", self.deprecated);
        let var = doc.as_ref().and_then(|d| d.tag("var"));
        if let Some(t) = var.and_then(|t| t.doc_type(ctx, ns, scope)) {
            ext.set("doc_type", Field::Type(t));
        }
        s.ext = ext.into_values();
        s
    }
}
