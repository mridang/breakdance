//! The callable symbols: one method of a class, or one namespace-level function, with its
//! signature, modifiers, docblock and the input fields kept in `ext`.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::declaration::Declaration;
use crate::languages::php::convert::ext::{Ext, Field};
use crate::languages::php::convert::method_docs::MethodDocs;
use crate::languages::php::convert::scope::Scope;
use crate::languages::php::input::{Class, ClassKind, Method};
use crate::model::*;

impl Method {
    /// Builds the symbol of this callable: a method of `owner`, or a namespace-level function when
    /// `owner` is `None`. `class_scope` holds the type parameters of the declaring class.
    pub(crate) fn symbol(
        &self,
        ctx: &Ctx,
        owner: Option<&Class>,
        ns: &str,
        class_scope: &Scope,
    ) -> Symbol {
        let kind = match owner {
            None => Kind::Function,
            Some(_) if self.name.eq_ignore_ascii_case("__construct") => Kind::Constructor,
            Some(_) => Kind::Method,
        };
        let owner_name = owner.map(|c| c.name.as_str());
        let id = match owner_name {
            Some(name) => format!("{name}::{}()", self.name),
            None => self.name.clone(),
        };
        let short = self.name.rsplit('\\').next().unwrap_or(&self.name);
        let Declaration { symbol: mut s, doc } = Declaration::new(
            id,
            kind,
            short,
            owner_name,
            self.doc_comment.as_deref(),
            self.deprecated,
        );
        s.visibility = Visibility::from_php(&self.visibility);
        s.type_params = TypeParam::from_doc(ctx, doc.as_ref(), ns);
        let scope = Scope::of(&s.type_params).with(class_scope);

        if self.is_static {
            s.modifiers.push("static".into());
        }
        let in_interface = owner.is_some_and(|c| c.kind == ClassKind::Interface);
        if self.is_abstract && !in_interface {
            s.modifiers.push("abstract".into());
        }
        if self.is_final {
            s.modifiers.push("final".into());
        }

        let mut ext = Ext::default();
        ext.raw(
            &self.visibility,
            self.doc_comment.as_deref(),
            None,
            self.return_type.as_ref(),
        );
        ext.flag("static", self.is_static);
        ext.flag("abstract", self.is_abstract);
        ext.flag("final", self.is_final);
        ext.flag("deprecated", self.deprecated);
        if !self.parameters.is_empty() {
            let fields = self.parameters.iter().map(|p| p.input_field()).collect();
            ext.set("parameters", Field::Array(fields));
        }
        let docs = MethodDocs::read(ctx, doc.as_ref(), ns, &scope);
        if !docs.param_types.is_empty() {
            let fields = docs
                .param_types
                .into_iter()
                .map(|(name, t)| (name, Field::Type(t)))
                .collect();
            ext.set("param_doc_types", Field::Object(fields));
        }
        if let Some(t) = docs.return_type {
            ext.set("return_doc_type", Field::Type(t));
        }
        if let Some(l) = self.line {
            ext.set("line", Field::Number(l));
        }
        s.ext = ext.into_values();

        s.signature = Some(Signature {
            params: self.parameters.iter().map(|p| p.native(ctx, ns)).collect(),
            returns: self.return_type.as_ref().map(|t| t.native(ctx, ns)),
            throws: docs.throws,
        });
        s
    }
}
