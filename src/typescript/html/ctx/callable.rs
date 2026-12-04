//! Builds functions, methods and constructors from signature entries.

use super::base::slot;
use super::*;

impl HtmlCtx {
    pub(crate) fn callable(&mut self, kind: Kind, e: &Entry<TsSig>, scope: &[String]) {
        let slot = slot(e);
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
            .map(parse_tparams)
            .unwrap_or_default();
        let mut scope: Vec<String> = scope.to_vec();
        scope.extend(type_params.iter().map(|t| t.name.clone()));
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
                        ty: q.ty.as_deref().map(|t| type_ref(t, &scope)),
                        optional: q.optional || default.is_some(),
                        default,
                    }
                })
                .collect(),
            returns: sig.ty.as_deref().map(|t| type_ref(t, &scope)),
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
