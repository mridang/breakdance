//! Rules for a type or member that becomes sealed or abstract.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Catches an API symbol that becomes `sealed`.
///
/// Old: `public class Client`. New: `public sealed class Client`.
///
/// Why it breaks users: any subclass of `Client` no longer compiles.
///
/// Exceptions: symbols that were already sealed, and symbols that were not API on the old side.
pub(crate) struct SealedAdded;

impl Spec for SealedAdded {
    const ID: &'static str = "SEALED_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} became sealed";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| !o.has("sealed") && n.has("sealed"))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

/// Catches an API member that becomes `abstract`, so every subclass must now implement it.
///
/// Old: `public virtual void Fetch() {}`. New: `public abstract void Fetch();`.
///
/// Why it breaks users: each existing subclass that does not implement `Fetch` no longer
/// compiles.
///
/// Exceptions: members that were already abstract, and members that were not API on the old side.
pub(crate) struct AbstractAdded;

impl Spec for AbstractAdded {
    const ID: &'static str = "ABSTRACT_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} became abstract";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| !o.has("abstract") && n.has("abstract"))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}
