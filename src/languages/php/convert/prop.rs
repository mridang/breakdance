//! The property symbols: visibility, static and readonly modifiers, default value and the docblock
//! type in `ext`.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::declaration::Declaration;
use crate::languages::php::convert::ext::{Ext, Field};
use crate::languages::php::convert::scope::Scope;
use crate::languages::php::input::{Class, Prop};
use crate::model::*;

impl Prop {
    /// Builds the symbol of this property of `class`, keyed by its `$name`. `scope` holds the
    /// class's type parameters.
    pub(crate) fn symbol(&self, ctx: &Ctx, class: &Class, ns: &str, scope: &Scope) -> Symbol {
        let Declaration { symbol: mut s, doc } = Declaration::new(
            format!("{}::${}", class.name, self.name),
            Kind::Property,
            &self.name,
            Some(&class.name),
            self.doc_comment.as_deref(),
            self.deprecated,
        );
        s.visibility = Visibility::from_php(&self.visibility);
        if self.is_static {
            s.modifiers.push("static".into());
        }
        if self.readonly {
            s.modifiers.push("readonly".into());
        }
        if self.has_default {
            s.value = Some(self.default.render());
        }
        let mut ext = Ext::default();
        ext.raw(&self.visibility, self.doc_comment.as_deref(), None, None);
        ext.flag("static", self.is_static);
        ext.flag("readonly", self.readonly);
        ext.flag("has_default", self.has_default);
        ext.flag("deprecated", self.deprecated);
        let var = doc.as_ref().and_then(|d| d.tag("var"));
        if let Some(t) = var.and_then(|t| t.doc_type(ctx, ns, scope)) {
            ext.set("doc_type", Field::Type(t));
        }
        s.ext = ext.into_values();
        s
    }
}
