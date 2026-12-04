//! Builds the symbols of callables (methods, accessors, constructors and functions) and reads the
//! type parameters of a declaration or callable.

use super::builder::Builder;
use super::ext::Ext;
use super::facts::Facts;
use crate::base::html::Entry;
use crate::languages::dart::package::{Param, ParamKind as Dp, Sig, TypeParam as Dtp};
use crate::model::{Kind, Param as MParam, ParamKind, Signature, Symbol, TypeParam};

impl Builder {
    /// The type parameters of a declaration or callable, with their bounds.
    pub(super) fn type_params(&self, tps: &[Dtp]) -> Vec<TypeParam> {
        tps.iter()
            .map(|t| TypeParam {
                name: t.name.clone(),
                bounds: t.bound.iter().map(|b| self.ctx.type_ref(b, None)).collect(),
                variance: None,
                default: None,
            })
            .collect()
    }

    /// The symbol of a callable: its signature, its parameters and its static, abstract and const
    /// modifiers.
    pub(super) fn callable(
        &self,
        id: String,
        kind: Kind,
        e: &Entry<Sig>,
        parent: Option<&str>,
    ) -> Symbol {
        let mut sym = self.base(id, kind, &e.name, Facts::member(e), parent);
        sym.type_params = self.type_params(&e.sig.type_params);
        let params = e.sig.params.as_deref().unwrap_or(&[]);
        sym.signature = Some(Signature {
            params: params.iter().map(|p| self.param(p)).collect(),
            returns: e.sig.returns.as_deref().map(|t| self.ctx.type_ref(t, None)),
            throws: vec![],
        });
        Ext::new(&mut sym).parameters(params);
        let f = e.sig.flags;
        for (on, m) in [
            (f.is_static, "static"),
            (f.is_abstract, "abstract"),
            (f.is_const, "const"),
        ] {
            if on {
                sym.modifiers.push(m.into());
            }
        }
        sym
    }

    /// A parameter of a signature: its kind says whether it is positional or named, and whether it
    /// is required.
    fn param(&self, p: &Param) -> MParam {
        let (kind, optional) = match p.kind {
            Dp::RequiredPositional => (ParamKind::Positional, false),
            Dp::OptionalPositional => (ParamKind::Positional, true),
            Dp::RequiredNamed => (ParamKind::KeywordOnly, false),
            Dp::OptionalNamed => (ParamKind::KeywordOnly, true),
        };
        MParam {
            name: p.name.clone(),
            kind,
            ty: p.ty.as_deref().map(|t| self.ctx.type_ref(t, None)),
            optional,
            default: p.default.clone(),
        }
    }
}
