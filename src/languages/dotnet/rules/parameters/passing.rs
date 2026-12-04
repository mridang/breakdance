//! Rules for a parameter whose kind or passing mode changes.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// A parameter passed by reference (`ref`, `out`), or one that changes to or from that way.
pub(crate) fn is_by_ref(kind: &str) -> bool {
    matches!(kind, "by_ref" | "out")
}

/// Catches a parameter whose kind changes between a value and a variadic (`params`) form.
///
/// Old: `void Log(string message)`. New: `void Log(params string[] messages)`.
///
/// Why it breaks users: the call shape the caller wrote no longer binds to the parameter the
/// same way.
///
/// Exceptions: changes that involve `ref` or `out` passing, which are reported by
/// `PARAMETER_BY_REFERENCE_CHANGED`.
pub(crate) struct ParameterKindChanged;

impl Spec for ParameterKindChanged {
    const ID: &'static str = "PARAMETER_KIND_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed the kind of parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if let Some(op) = o.param(&p.name)
                    && op.kind != p.kind
                    && !is_by_ref(&op.kind)
                    && !is_by_ref(&p.kind)
                {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}

/// Catches a parameter that starts or stops being passed by reference (`ref`, `out`).
///
/// Old: `bool TryParse(string s, int value)`. New: `bool TryParse(string s, ref int value)`.
///
/// Why it breaks users: the call site must now pass the argument by reference, so existing calls
/// no longer compile.
///
/// Exceptions: a parameter whose passing mode is the same on both sides.
pub(crate) struct ParameterByReferenceChanged;

impl Spec for ParameterByReferenceChanged {
    const ID: &'static str = "PARAMETER_BY_REFERENCE_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed how it passes parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if let Some(op) = o.param(&p.name)
                    && op.kind != p.kind
                    && (is_by_ref(&op.kind) || is_by_ref(&p.kind))
                {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}
