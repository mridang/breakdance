//! The members of a class-like declaration: its fields, enum cases, accessors, methods and
//! constructors. An accessor whose name a declared field or enum constant stands for is kept aside
//! under `dedupedMembers` of the owner.

use super::builder::Builder;
use super::ext::Ext;
use crate::base::html::Entry;
use crate::languages::dart::package::{Ctor, Kind as Dart, Sig};
use crate::model::Kind;
use std::collections::BTreeSet;

impl Builder {
    /// Adds the members of the declaration `e`, whose id is `owner`, in the order the snapshot
    /// lists them: fields, enum cases, getters, setters, methods and constructors.
    pub(super) fn members(&mut self, e: &Entry<Sig>, owner: &str, is_enum: bool) {
        let owner_idx = self.out.len().saturating_sub(1);
        let of = |k: Dart| -> Vec<&Entry<Sig>> {
            e.members.iter().filter(|m| m.sig.kind == k).collect()
        };
        let fields = of(Dart::Field);
        let constants = of(Dart::EnumConstant);
        let const_names: Vec<&str> = constants.iter().map(|c| c.name.as_str()).collect();
        let mut drop: BTreeSet<&str> = const_names.iter().copied().collect();
        let mut deduped: Vec<(&str, &Entry<Sig>)> = vec![];
        for &f in &fields {
            if const_names.contains(&f.name.as_str()) {
                continue;
            }
            drop.insert(f.name.as_str());
            let sym = self.field(format!("{owner}.{}", f.name), f, Some(owner), false);
            self.out.push(sym);
        }
        if is_enum {
            self.enum_cases(owner, &e.name, &constants, &fields);
        }
        for &g in &of(Dart::Getter) {
            if drop.contains(g.name.as_str()) {
                deduped.push(("getters", g));
                continue;
            }
            let mut sym = self.callable(
                format!("{owner}.{}", g.name),
                Kind::Property,
                g,
                Some(owner),
            );
            sym.modifiers.push("get".into());
            sym.ty = sym.signature.as_ref().and_then(|s| s.returns.clone());
            self.out.push(sym);
        }
        for &s in &of(Dart::Setter) {
            if drop.contains(s.name.as_str()) {
                deduped.push(("setters", s));
                continue;
            }
            let mut sym = self.callable(
                format!("{owner}.{}=", s.name),
                Kind::Property,
                s,
                Some(owner),
            );
            sym.modifiers.push("set".into());
            sym.ty = sym
                .signature
                .as_ref()
                .and_then(|x| x.params.first())
                .and_then(|p| p.ty.clone());
            self.out.push(sym);
        }
        for &m in &of(Dart::Method) {
            let sym = self.callable(format!("{owner}.{}", m.name), Kind::Method, m, Some(owner));
            self.out.push(sym);
        }
        for &c in &of(Dart::Constructor) {
            let mut sym = self.callable(
                format!("{owner}.{}", c.name),
                Kind::Constructor,
                c,
                Some(owner),
            );
            let factory = c.sig.ctor == Some(Ctor::Factory);
            if factory {
                sym.modifiers.push("factory".into());
            }
            Ext::new(&mut sym).ctor_kind(if factory { "factory" } else { "generative" });
            self.out.push(sym);
        }
        if !deduped.is_empty() {
            if let Some(o) = self.out.get_mut(owner_idx).filter(|o| o.id == owner) {
                Ext::new(o).deduped(&deduped);
            }
        }
    }
}
