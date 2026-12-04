//! Builds the symbols of an object entry and its members, whatever kind of page it came from.

use super::base::{extra, slot};
use super::*;

impl HtmlCtx {
    /// Builds the symbol of `e`, then those of its members. `scope` names the type parameters in
    /// reach of `e`.
    pub(crate) fn build(&mut self, e: &Entry<TsSig>, scope: &[String]) {
        match e.kind {
            "unresolved" => {
                let reason = extra::<String>(e, "reason").unwrap_or_default();
                self.note(&e.path, &reason);
            }
            "function" => self.callable(Kind::Function, e, scope),
            "method" => self.callable(Kind::Method, e, scope),
            "constructor" => self.callable(Kind::Constructor, e, scope),
            "call_signature" => {
                self.callable(Kind::Method, e, scope);
                if let Some(last) = self.out.last_mut() {
                    last.ext.insert("call_signature".into(), json!(true));
                }
            }
            "property" => self.property(e, scope),
            "enum_case" => self.enum_member(e),
            "index_signature" => self.index_signature(e, scope),
            "namespace" | "module" => self.namespace_page(e),
            "variable" | "constant" | "type_alias" => self.value_page(e),
            "class" | "interface" | "enum" => self.class_page(e),
            _ => {}
        }
    }

    pub(crate) fn page_symbol(&self, e: &Entry<TsSig>, kind: Kind) -> Symbol {
        let mut s = Symbol::new(e.path.clone(), kind, e.name.clone());
        s.visibility = Visibility::Public;
        s.parent = slot(e).parent;
        s.modifiers = slot(e).modifiers;
        self.decorate(&mut s, e);
        s
    }

    pub(crate) fn namespace_page(&mut self, e: &Entry<TsSig>) {
        let mut s = self.page_symbol(e, Kind::Other);
        s.ext.insert("ts_kind".into(), json!(e.kind));
        self.out.push(s);
    }

    pub(crate) fn value_page(&mut self, e: &Entry<TsSig>) {
        let sig = &e.sig.sig;
        let type_params = sig
            .tparams
            .as_deref()
            .map(parse_tparams)
            .unwrap_or_default();
        let scope: Vec<String> = type_params.iter().map(|t| t.name.clone()).collect();
        let kind = match e.kind {
            "constant" => Kind::Constant,
            "variable" => Kind::Variable,
            _ => Kind::TypeAlias,
        };
        let mut s = self.page_symbol(e, kind);
        s.type_params = type_params;
        s.ty = sig.ty.as_deref().map(|t| type_ref(t, &scope));
        if kind != Kind::TypeAlias {
            s.value = sig.value.clone();
        }
        self.out.push(s);
    }
}
