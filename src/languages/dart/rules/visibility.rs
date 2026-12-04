//! Rules for symbols whose visibility narrows.

use super::facts::Facts;
use super::hit::{Hit, at_new};
use crate::ir::vocab::Visibility;

/// A public symbol keeps its name but is no longer public (Dart privacy is the leading underscore).
/// Starts from the old public set: `both()` only holds symbols public on both sides, so it would
/// never see a symbol that became private.
pub(super) fn visibility_narrowed(f: &Facts) -> Vec<Hit> {
    f.old
        .pubsym
        .iter()
        .filter_map(|q| {
            let after = f.new.syms.get(q)?.visibility?;
            (after != Visibility::Public).then(|| at_new(f, q, after.as_str().to_owned()))
        })
        .collect()
}
