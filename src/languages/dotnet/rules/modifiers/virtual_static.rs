//! Rules for a member that stops being virtual, or moves between static and instance.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Catches an API member that was `virtual` or `abstract` and is neither on the new side.
///
/// Old: `public virtual void Fetch()`. New: `public void Fetch()`.
///
/// Why it breaks users: a subclass that overrides `Fetch` no longer overrides anything, and the
/// override now fails to compile.
///
/// Exceptions: a member that stays `virtual`, `abstract` or `override`, and non-API members.
pub(crate) struct VirtualRemoved;

impl Spec for VirtualRemoved {
    const ID: &'static str = "VIRTUAL_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} is no longer virtual";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| {
                (o.has("virtual") || o.has("abstract"))
                    && !(n.has("virtual") || n.has("abstract") || n.has("override"))
            })
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

/// Catches an API member that changes between `static` and instance.
///
/// Old: `public void Fetch()`. New: `public static void Fetch()`.
///
/// Why it breaks users: `client.Fetch()` no longer binds, and `Client.Fetch()` no longer binds
/// the other way round.
///
/// Exceptions: members that keep the same static-ness, and non-API members.
pub(crate) struct StaticChanged;

impl Spec for StaticChanged {
    const ID: &'static str = "STATIC_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed between static and instance";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| o.has("static") != n.has("static"))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}
