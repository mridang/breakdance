//! Review rules for parameters whose type changes or which disappear: a person judges the effect.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::{common, text_or_none};
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Flags a parameter, matched by name, whose type text changes.
///
/// Old: `void Send(string to)`. New: `void Send(Address to)`.
///
/// Why it needs review: a widened type can be harmless while a narrowed or unrelated type breaks
/// every caller, and the rule cannot tell which.
///
/// Exceptions: parameters whose type text is the same on both sides, and parameters that are not
/// present on both sides.
pub(crate) struct ParameterTypeChanged;

impl Spec for ParameterTypeChanged {
    const ID: &'static str = "PARAMETER_TYPE_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str =
        "{kind} {symbol} changed the type of parameter {param} from {old} to {new}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for before in &o.params {
                if let Some(after) = n.param(&before.name)
                    && before.ty != after.ty
                {
                    out.push(n.hit(vec![
                        ("param", before.name.clone()),
                        ("old", text_or_none(&before.ty)),
                        ("new", text_or_none(&after.ty)),
                    ]));
                }
            }
        }
        out
    }
}

/// Flags a parameter, matched by name, that the new overload no longer has.
///
/// Old: `void Send(string to, int retries)`. New: `void Send(string to)`.
///
/// Why it needs review: callers that pass the argument stop compiling, but a removed parameter
/// that was unused may be a safe cleanup.
///
/// Exceptions: a parameter that is still present under the same name on the new side.
pub(crate) struct ParameterRemoved;

impl Spec for ParameterRemoved {
    const ID: &'static str = "PARAMETER_REMOVED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} removed parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for before in &o.params {
                if n.param(&before.name).is_none() {
                    out.push(n.hit(vec![("param", before.name.clone())]));
                }
            }
        }
        out
    }
}
