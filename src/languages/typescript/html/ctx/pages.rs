//! Dispatches object entries to their builders, and builds namespace and value symbols.

use super::HtmlCtx;
use crate::base::html::Entry;
use crate::languages::typescript::html::ext::Ext;
use crate::languages::typescript::html::scope::Scope;
use crate::languages::typescript::html::slot::Slot;
use crate::languages::typescript::html::ts_sig::TsSig;
use crate::languages::typescript::html::type_params::TypeParams;
use crate::model::*;

impl HtmlCtx {
    /// Builds the symbol of `e`, then those of its members. `scope` names the type parameters in
    /// reach of `e`.
    pub(crate) fn build(&mut self, e: &Entry<TsSig>, scope: &Scope) {
        match e.kind {
            "unresolved" => {
                self.note(&e.path, e.sig.reason.as_deref().unwrap_or_default());
            }
            "function" => self.callable(Kind::Function, e, scope),
            "method" => self.callable(Kind::Method, e, scope),
            "constructor" => self.callable(Kind::Constructor, e, scope),
            "call_signature" => {
                self.callable(Kind::Method, e, scope);
                if let Some(last) = self.out.last_mut() {
                    Ext::Flag("call_signature").apply(last);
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
        let placed = Slot::of(e);
        let mut s = Symbol::new(e.path.clone(), kind, e.name.clone());
        s.visibility = Visibility::Public;
        s.parent = placed.parent;
        s.modifiers = placed.modifiers;
        self.decorate(&mut s, e);
        s
    }

    pub(crate) fn namespace_page(&mut self, e: &Entry<TsSig>) {
        let mut s = self.page_symbol(e, Kind::Other);
        Ext::Text("ts_kind", e.kind.to_string()).apply(&mut s);
        self.out.push(s);
    }

    pub(crate) fn value_page(&mut self, e: &Entry<TsSig>) {
        let sig = &e.sig.sig;
        let type_params = sig
            .tparams
            .as_deref()
            .map(TypeParams::parse)
            .unwrap_or_default();
        let scope = Scope::of(&type_params);
        let kind = match e.kind {
            "constant" => Kind::Constant,
            "variable" => Kind::Variable,
            _ => Kind::TypeAlias,
        };
        let mut s = self.page_symbol(e, kind);
        s.type_params = type_params;
        s.ty = sig.ty.as_deref().map(|t| scope.type_ref(t));
        if kind != Kind::TypeAlias {
            s.value = sig.value.clone();
        }
        self.out.push(s);
    }
}
