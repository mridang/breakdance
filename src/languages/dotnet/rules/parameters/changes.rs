//! Rules for a parameter whose written default value changes.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Catches a parameter whose written default value changes.
///
/// Old: `void Retry(int times = 3)`. New: `void Retry(int times = 5)`.
///
/// Why it breaks users: calls that omit the argument now run with a different value, which is
/// silent behaviour change rather than a compile error.
///
/// Exceptions: a parameter that gains or loses its default (see `PARAMETER_BECAME_REQUIRED`),
/// and parameters whose default text is the same on both sides.
pub(crate) struct ParameterChangedDefault;

impl Spec for ParameterChangedDefault {
    const ID: &'static str = "PARAMETER_CHANGED_DEFAULT";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed the default of parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if let Some(op) = o.param(&p.name)
                    && let (Some(before), Some(after)) = (&op.default, &p.default)
                    && before != after
                {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}
