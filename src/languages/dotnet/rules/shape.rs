//! Rules for a member that stays but becomes less visible or changes its kind.

use super::compare::{common, rank};
use super::hit::Hit;
use super::side::Side;
use super::spec::Spec;
use crate::ir::rule::Severity;

/// Catches a public or protected member whose visibility drops on the new side.
///
/// Old: `public void Fetch()`. New: `internal void Fetch()`.
///
/// Why it breaks users: callers outside the assembly can no longer reach the member.
///
/// Exceptions: members that were not API on the old side, such as internal or hidden ones.
pub(crate) struct VisibilityNarrowed;

impl Spec for VisibilityNarrowed {
    const ID: &'static str = "VISIBILITY_NARROWED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} was narrowed to {visibility}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if let (Some(before), Some(after)) = (o.visibility, n.visibility)
                && rank(after) < rank(before)
            {
                out.push(n.hit(vec![("visibility", after.as_str().to_owned())]));
            }
        }
        out
    }
}

/// Catches an API symbol that keeps its qualified name but changes its kind word.
///
/// Old: `public class Client`. New: `public interface Client`.
///
/// Why it breaks users: code that instantiates the type, inherits from it or uses it in the
/// other role no longer compiles.
///
/// Exceptions: a symbol whose kind word is the same on both sides, and symbols that are not API.
pub(crate) struct KindChanged;

impl Spec for KindChanged {
    const ID: &'static str = "KIND_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed kind to {new_kind}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if o.kind_word != n.kind_word {
                let mut hit = n.hit(vec![("new_kind", n.kind_word.clone())]);
                hit.kind = o.kind_word.clone();
                out.push(hit);
            }
        }
        out
    }
}
