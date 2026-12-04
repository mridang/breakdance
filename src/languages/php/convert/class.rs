//! The class-level symbol of one class-like entry: kind, modifiers, docs and template parameters,
//! with the input fields kept in `ext`.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::declaration::Declaration;
use crate::languages::php::convert::ext::{Ext, Field};
use crate::languages::php::input::{Class, ClassKind};
use crate::model::*;

impl ClassKind {
    /// The model kind of the entry.
    fn model_kind(self) -> Kind {
        match self {
            ClassKind::Class => Kind::Class,
            ClassKind::Interface => Kind::Interface,
            ClassKind::Trait => Kind::Trait,
            ClassKind::Enum => Kind::Enum,
        }
    }
}

impl Class {
    /// Builds the symbol of this class-like entry. `ns` is the namespace the class is declared in.
    pub(crate) fn symbol(&self, ctx: &Ctx, ns: &str) -> Symbol {
        let short = self.name.rsplit('\\').next().unwrap_or(&self.name);
        let kind = self.kind.model_kind();
        let Declaration {
            symbol: mut cs,
            doc,
        } = Declaration::new(
            self.name.clone(),
            kind,
            short,
            None,
            self.doc_comment.as_deref(),
            false,
        );
        cs.visibility = Visibility::Public;
        if self.is_abstract && kind == Kind::Class {
            cs.modifiers.push("abstract".into());
        }
        if self.is_final {
            cs.modifiers.push("final".into());
        }
        let mut ext = Ext::default();
        if let Some(f) = &self.file {
            ext.set("file", Field::Text(f.clone()));
        }
        ext.raw("", self.doc_comment.as_deref(), None, None);
        ext.set("kind", Field::Text(self.kind.as_str().into()));
        ext.flag("abstract", self.is_abstract);
        ext.flag("final", self.is_final);
        cs.ext = ext.into_values();
        cs.type_params = TypeParam::from_doc(ctx, doc.as_ref(), ns);
        cs
    }
}
