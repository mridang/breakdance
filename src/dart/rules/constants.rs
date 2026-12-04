//! Rules for constants whose written value changes.

use super::facts::Facts;
use super::hit::{Hit, at_new};
use crate::ir::vocab::SymbolKind;

/// A constant whose written value changes: code compiled against the old value now gets another
/// one.
pub(super) fn constant_value_changed(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            let constant =
                f.new.has_mod(q, "const") || f.new.syms[*q].kind == Some(SymbolKind::Constant);
            constant
                && matches!(
                    (f.old.values.get(*q), f.new.values.get(*q)),
                    (Some(o), Some(n)) if o != n
                )
        })
        .map(|q| at_new(f, q, "value"))
        .collect()
}
