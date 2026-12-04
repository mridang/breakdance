//! Rules for a property that loses the setter callers used.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::{api_setter, common};
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Catches a property whose public or protected setter is removed or made private.
///
/// Old: `public string Name { get; set; }`. New: `public string Name { get; }`.
///
/// Why it breaks users: assignments such as `client.Name = "x"` no longer compile.
///
/// Exceptions: a setter that was already non-API (private or internal), and a property that
/// keeps an API setter.
pub(crate) struct SetterRemoved;

impl Spec for SetterRemoved {
    const ID: &'static str = "SETTER_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} lost its setter";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| api_setter(&o.setter) && !api_setter(&n.setter))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}
