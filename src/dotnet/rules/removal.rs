//! Rules for public and protected members that a new version no longer has.

use super::compare::removed;
use super::hit::Hit;
use super::side::Side;
use super::spec::Spec;
use crate::ir::rule::Severity;
use crate::ir::vocab::Visibility;

/// Catches a public member, type or constructor that the old version had and the new one lacks.
///
/// Old: `public void Fetch()` on `Client`. New: `Fetch` is deleted.
///
/// Why it breaks users: every caller that names the removed member fails to compile, and a
/// binary built against the old assembly fails at load time.
///
/// Exceptions: members hidden with `EditorBrowsable(Never)` or internal, and an overload that
/// stays callable on the new side with optional parameters added at the end.
pub(crate) struct PublicRemoved;

impl Spec for PublicRemoved {
    const ID: &'static str = "OBJECT_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "public {kind} {symbol} was removed";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        removed(old, new, |m| {
            m.visibility == Some(Visibility::Public) && !m.internal
        })
    }
}

/// Catches a protected member, type or constructor that the old version had and the new one lacks.
///
/// Old: `protected void Reset()` on a non-sealed `Client`. New: `Reset` is deleted.
///
/// Why it breaks users: a subclass that overrides or calls the member no longer compiles, and
/// an override in a subclass no longer matches anything.
///
/// Exceptions: members hidden with `EditorBrowsable(Never)` or internal, and an overload that
/// stays callable on the new side with optional parameters added at the end.
pub(crate) struct ProtectedRemoved;

impl Spec for ProtectedRemoved {
    const ID: &'static str = "PROTECTED_OBJECT_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "protected {kind} {symbol} was removed";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        removed(old, new, |m| {
            m.visibility == Some(Visibility::Protected) && !m.internal
        })
    }
}
