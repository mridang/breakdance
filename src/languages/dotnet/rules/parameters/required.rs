//! Rules for parameters that a new version makes required.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Catches a new required parameter that the old overload did not have.
///
/// Old: `void Send(string to)`. New: `void Send(string to, int retries)`.
///
/// Why it breaks users: every existing call `Send(to)` now fails to compile.
///
/// Exceptions: optional parameters (with a default value), and parameters of a member that was not
/// API on the old side.
pub(crate) struct RequiredParameterAdded;

impl Spec for RequiredParameterAdded {
    const ID: &'static str = "REQUIRED_PARAMETER_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} gained the required parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if !p.optional && o.param(&p.name).is_none() {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}

/// Catches an optional parameter that becomes required on the new side.
///
/// Old: `void Connect(string host, int port = 80)`. New: `void Connect(string host, int port)`.
///
/// Why it breaks users: calls that relied on the default value no longer compile.
///
/// Exceptions: a parameter that was already required, and one that is new (see
/// `REQUIRED_PARAMETER_ADDED`).
pub(crate) struct ParameterBecameRequired;

impl Spec for ParameterBecameRequired {
    const ID: &'static str = "PARAMETER_BECAME_REQUIRED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} made the parameter {param} required";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in n.params.iter().filter(|p| !p.optional) {
                if o.param(&p.name).is_some_and(|op| op.optional) {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}
