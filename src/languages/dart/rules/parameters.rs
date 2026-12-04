//! Rules for parameters that disappear, become required, or move position.

use super::facts::Facts;
use super::hit::{Hit, at_new};

/// A parameter is still present when the new signature has one with its name or at its position.
pub(super) fn parameter_removed(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let new = f.new.params_of(q);
        for p in f.old.params_of(q) {
            if !new.iter().any(|x| x.name == p.name) && !new.iter().any(|x| x.pos == p.pos) {
                out.push(at_new(f, q, p.name.as_str()));
            }
        }
    }
    out
}

/// A new required parameter that no old parameter has by name.
pub(super) fn parameter_added_required(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let old = f.old.params_of(q);
        for p in f.new.params_of(q) {
            if !p.optional && !old.iter().any(|x| x.name == p.name) {
                out.push(at_new(f, q, p.name.as_str()));
            }
        }
    }
    out
}

/// An optional parameter that becomes required at the same position and name.
pub(super) fn parameter_changed_required(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                if o.pos == n.pos && o.name == n.name && o.optional && !n.optional {
                    out.push(at_new(f, q, n.name.as_str()));
                }
            }
        }
    }
    out
}

/// A positional parameter that keeps its name at another position.
pub(super) fn parameter_reordered(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q).iter().filter(|p| p.kind == "positional") {
            for n in f.new.params_of(q) {
                if n.kind == "positional" && n.name == o.name && n.pos != o.pos {
                    out.push(at_new(f, q, o.name.as_str()));
                }
            }
        }
    }
    out
}
