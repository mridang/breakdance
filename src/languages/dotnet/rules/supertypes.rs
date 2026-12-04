//! Review rule for a type whose base type or implemented interfaces change.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Flags a type whose base type or list of interfaces changes.
///
/// Old: `class Client : Base`. New: `class Client : Base, IDisposable`.
///
/// Why it needs review: a new interface may add members that implementers must provide (those are
/// caught by `INTERFACE_MEMBER_ADDED`), and a removed one breaks code that relies on the
/// conversion.
///
/// Exceptions: types whose base list is the same on both sides, including the order of the
/// interfaces.
pub(crate) struct SupertypesChanged;

impl Spec for SupertypesChanged {
    const ID: &'static str = "SUPERTYPES_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed its base types or interfaces";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| o.supertypes != n.supertypes)
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}
