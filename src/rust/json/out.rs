//! Rustdoc JSON conversion of Out, ImplInfo, finish.

use crate::model::{Symbol, Unresolved};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

use super::*;

#[derive(Default)]
pub(crate) struct Out {
    pub(crate) syms: Vec<Symbol>,
    pub(crate) acc: BTreeMap<String, Acc>,
}

pub(crate) struct ImplInfo {
    pub(crate) for_text: String,
    pub(crate) generics: String,
    pub(crate) wheres: Vec<String>,
}

impl Out {
    pub(crate) fn finish(mut self, ctx: &Ctx) -> Vec<Symbol> {
        for s in &mut self.syms {
            if let Some(a) = self.acc.remove(&s.id) {
                s.supertypes.extend(a.supertypes);
                let mut seen = BTreeSet::new();
                s.supertypes
                    .retain(|t| seen.insert((t.relation.clone(), t.ty.text.clone())));
                s.supertypes
                    .sort_by(|a, b| (&a.ty.text, &a.relation).cmp(&(&b.ty.text, &b.relation)));
                let mut impls = a.impls;
                impls.sort_by_key(|v| v.to_string());
                if !impls.is_empty() {
                    s.ext.insert("trait_impls".into(), Value::Array(impls));
                }
            }
        }
        let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, s) in self.syms.iter().enumerate() {
            groups.entry(s.id.clone()).or_default().push(i);
        }
        for (id, mut idxs) in groups {
            if idxs.len() < 2 {
                continue;
            }
            let impl_for = |s: &Symbol| {
                s.ext
                    .get("impl_for")
                    .and_then(Value::as_str)
                    .map(String::from)
            };
            if idxs.iter().all(|&i| impl_for(&self.syms[i]).is_some()) {
                for &i in &idxs {
                    let f = impl_for(&self.syms[i]).unwrap_or_default();
                    self.syms[i].id = format!("{id}@{f}");
                }
                continue;
            }
            idxs.sort_by_key(|&i| {
                let s = &self.syms[i];
                (kind_rank(s.kind), format!("{:?}", s.kind), impl_for(s))
            });
            for (n, &i) in idxs.iter().enumerate().skip(1) {
                let kind = format!("{:?}", self.syms[i].kind).to_lowercase();
                self.syms[i].id = if n == 1 {
                    format!("{id}#{kind}")
                } else {
                    format!("{id}#{kind}{n}")
                };
                ctx.unresolved.borrow_mut().push(Unresolved {
                    symbol: Some(self.syms[i].id.clone()),
                    reason: format!("id collision with `{id}`; disambiguated"),
                });
            }
        }
        self.syms
    }
}
