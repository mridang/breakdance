//! Rustdoc JSON conversion of kind_rank, note, children, ns_of_target.

use crate::model::{Kind, Unresolved};
use serde_json::Value;

use super::*;

pub(crate) fn kind_rank(k: Kind) -> u8 {
    match k {
        Kind::Package => 0,
        Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait | Kind::TypeAlias => 1,
        Kind::Function | Kind::Method | Kind::Constant | Kind::Variable => 2,
        _ => 3,
    }
}

impl Ctx<'_> {
    pub(crate) fn note(&self, symbol: Option<String>, reason: impl Into<String>) {
        self.unresolved.borrow_mut().push(Unresolved {
            symbol,
            reason: reason.into(),
        });
    }

    pub(crate) fn children(&self, id: u64) -> Vec<u64> {
        let Some(item) = self.index.get(&id) else {
            return vec![];
        };
        let (k, inner) = item_kind(item);
        let key = match k {
            "module" => "items",
            "enum" => "variants",
            _ => return vec![],
        };
        inner[key]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default()
    }

    pub(crate) fn ns_of_target(&self, t: Option<u64>) -> char {
        let Some(t) = t else { return 't' };
        if let Some(item) = self.index.get(&t) {
            return ns_of_kind(item_kind(item).0);
        }
        self.paths
            .get(&t)
            .map(|p| ns_of_kind(st(&p["kind"])))
            .unwrap_or('t')
    }
}
