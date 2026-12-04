//! Builds functions, methods and constructors from signature entries.

use super::HtmlCtx;
use crate::base::html::Entry;
use crate::languages::typescript::html::scope::Scope;
use crate::languages::typescript::html::slot::Slot;
use crate::languages::typescript::html::ts_sig::TsSig;
use crate::languages::typescript::html::type_params::TypeParams;
use crate::model::*;

impl HtmlCtx {
    /// Builds one callable from an entry that has a parameter list; anything else builds nothing.
    pub(crate) fn callable(&mut self, kind: Kind, e: &Entry<TsSig>, scope: &Scope) {
        let slot = Slot::of(e);
        let sig = &e.sig.sig;
        let Some(params) = sig.params.as_ref() else {
            return;
        };
        let key = params
            .iter()
            .map(|q| {
                let ty = q.ty.as_deref().unwrap_or("any").replace(' ', "");
                format!("{}{ty}", if q.rest { "..." } else { "" })
            })
            .collect::<Vec<_>>()
            .join(",");
        let id = self.unique(format!("{}({key})", slot.base));
        let type_params = sig
            .tparams
            .as_deref()
            .map(TypeParams::parse)
            .unwrap_or_default();
        let scope = scope.extended(&type_params);
        let signature = Signature {
            params: params
                .iter()
                .map(|q| {
                    let default = e
                        .sig
                        .defaults
                        .iter()
                        .find(|(n, _)| *n == q.name)
                        .map(|(_, d)| d.clone());
                    Param {
                        name: q.name.clone(),
                        kind: if q.rest {
                            ParamKind::Variadic
                        } else {
                            ParamKind::Positional
                        },
                        ty: q.ty.as_deref().map(|t| scope.type_ref(t)),
                        optional: q.optional || default.is_some(),
                        default,
                    }
                })
                .collect(),
            returns: sig.ty.as_deref().map(|t| scope.type_ref(t)),
            throws: vec![],
        };
        let mut modifiers = slot.modifiers.clone();
        if sig.optional && !modifiers.iter().any(|m| m == "optional") {
            modifiers.push("optional".into());
        }
        let mut s = Symbol::new(id, kind, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.type_params = type_params;
        s.signature = Some(signature);
        self.decorate(&mut s, e);
        self.out.push(s);
    }
}
