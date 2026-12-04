//! Rules for parameters that keep their place but change their kind, their written type or their
//! default.

use super::facts::Facts;
use super::hit::{Hit, at_new};
use super::relations::{is_dynamic, is_record, ok_in, undecided};

/// Positional and named status changes at the same position and name.
pub(super) fn parameter_changed_kind(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                if o.pos == n.pos && o.name == n.name && o.kind != n.kind {
                    let detail = format!("{}: {} -> {}", n.name, o.kind, n.kind);
                    out.push(at_new(f, q, detail));
                }
            }
        }
    }
    out
}

/// A parameter whose written type changes, matched by name or by a shared positional slot. A
/// parameter with `dynamic` on either side is not graded, as the former diff engine did.
pub(super) fn parameter_changed_type(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                let by_name = o.name == n.name;
                let by_position =
                    o.pos == n.pos && o.kind == "positional" && n.kind == "positional";
                if !(by_name || by_position) || o.ty == n.ty {
                    continue;
                }
                let (ot, nt) = (o.ty.as_str(), n.ty.as_str());
                if is_dynamic(ot) || is_dynamic(nt) {
                    continue;
                }
                let detail = format!("{}: {} -> {}", o.name, ot, nt);
                if is_record(ot) || is_record(nt) {
                    out.push(at_new(f, q, detail));
                } else if !undecided(&f.hier, ot, nt) && !ok_in(&f.hier, ot, nt) {
                    out.push(at_new(f, q, detail));
                }
            }
        }
    }
    out
}

/// An optional parameter that keeps its name and had a default gets a different default.
pub(super) fn parameter_changed_default(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                if o.name == n.name
                    && !o.default.is_empty()
                    && !n.default.is_empty()
                    && o.default != n.default
                {
                    out.push(at_new(f, q, n.name.as_str()));
                }
            }
        }
    }
    out
}
