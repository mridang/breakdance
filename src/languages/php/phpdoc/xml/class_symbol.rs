//! The class-like symbol of one declaration: a class, interface, trait or enum, with its kind,
//! modifiers, docs, location, template parameters and the supertypes it extends or implements.

use super::declaration::Declaration;
use super::docs::Docs;
use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::namespace::Namespace;
use crate::model::*;

/// One class-like declaration.
pub(crate) struct ClassSymbol<'a> {
    declaration: Declaration<'a>,
}

impl<'a> ClassSymbol<'a> {
    pub(crate) fn new(declaration: Declaration<'a>) -> Self {
        Self { declaration }
    }

    /// The symbol of the declaration, its id being the fully qualified name.
    pub(crate) fn symbol(&self, ctx: &Ctx) -> Symbol {
        let fq = self.declaration.full_name();
        let ns = Namespace::of(&fq).as_str();
        let node = self.declaration.element();
        let kind = self.kind();
        let docs = Docs::of(node);
        let mut s = Symbol::new(fq.clone(), kind, self.declaration.short_name());
        s.visibility = Visibility::Public;
        if kind == Kind::Class && node.flag("abstract") {
            s.modifiers.push("abstract".into());
        }
        if node.flag("final") {
            s.modifiers.push("final".into());
        }
        docs.apply(&mut s);
        s.location = self.declaration.location();
        s.type_params = TypeParam::from_doc(ctx, docs.doc(), ns);
        s.supertypes = self.supertypes(ctx, ns);
        s
    }

    /// The kind the element names: an interface, trait or enum, and a class otherwise.
    fn kind(&self) -> Kind {
        match self.declaration.kind() {
            "interface" => Kind::Interface,
            "trait" => Kind::Trait,
            "enum" => Kind::Enum,
            _ => Kind::Class,
        }
    }

    /// The `extends` entries, then the `implements` entries.
    fn supertypes(&self, ctx: &Ctx, ns: &str) -> Vec<Supertype> {
        let node = self.declaration.element();
        let extends = node.all("extends").map(|e| Supertype {
            relation: "extends".into(),
            ty: ctx.type_ref(e.trimmed_text(), false, ns, Some(false)),
        });
        let implements = node.all("implements").map(|i| Supertype {
            relation: "implements".into(),
            ty: ctx.type_ref(i.trimmed_text(), false, ns, Some(false)),
        });
        extends.chain(implements).collect()
    }
}
