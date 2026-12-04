//! Parameter default and kind rules: a default value changes, or a fixed parameter becomes a rest
//! one.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::callable_pairs;
use super::side::Side;

/// The parameters at a position whose default value text differs on both sides.
fn parameter_changed_default(old: &Side, new: &Side) -> Vec<Hit> {
    let mut out = Vec::new();
    for (o, n) in callable_pairs(old, new) {
        for p in &o.params {
            for q in n.params.iter().filter(|q| q.position == p.position) {
                if let (Some(a), Some(b)) = (&p.default, &q.default)
                    && a != b
                {
                    out.push(hit(n, format!("{}: {a} -> {b}", p.name)));
                }
            }
        }
    }
    out
}

/// The parameters at a position that changed between a rest and a fixed parameter.
fn parameter_changed_kind(old: &Side, new: &Side) -> Vec<Hit> {
    let mut out = Vec::new();
    for (o, n) in callable_pairs(old, new) {
        for p in &o.params {
            for q in n.params.iter().filter(|q| q.position == p.position) {
                if p.variadic != q.variadic {
                    out.push(hit(n, q.name.clone()));
                }
            }
        }
    }
    out
}

ts_rule!(
    /// PARAMETER_CHANGED_DEFAULT: a parameter's default value changed.
    ///
    /// Example: old `greet(name = "world")`, new `greet(name = "there")`.
    /// Why: callers that relied on the old default now get different behaviour without a compile
    /// error.
    /// Exceptions: a parameter that gains or loses its default is not compared here.
    ParameterChangedDefault,
    "PARAMETER_CHANGED_DEFAULT",
    "{symbol} parameter default changed: {detail}",
    parameter_changed_default
);

ts_rule!(
    /// PARAMETER_CHANGED_KIND: a parameter at the same position changed between rest and fixed.
    ///
    /// Example: old `join(sep: string, part: string)`, new `join(sep: string, ...parts: string[])`.
    /// Why: call sites that pass a fixed number of arguments no longer match the signature.
    /// Exceptions: positions where both sides have the same kind.
    ParameterChangedKind,
    "PARAMETER_CHANGED_KIND",
    "{symbol} parameter {detail} changed kind",
    parameter_changed_kind
);
