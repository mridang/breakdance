//! Rules for the return type of a callable.

use super::facts::Facts;
use super::hit::Hit;
use super::relations::grade_read;

/// A return type that is no longer accepted by the callers that read the old one.
pub(super) fn return_changed_type(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        if let (Some(ot), Some(nt)) = (f.old.returns.get(q), f.new.returns.get(q)) {
            if ot != nt {
                let detail = format!("{ot} -> {nt}");
                grade_read(f, q, ot, nt, &detail, &mut out);
            }
        }
    }
    out
}
