//! Rules for the type parameters of generic symbols.

use crate::ir::rule::Severity;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::{Member, Side};
use crate::languages::dotnet::rules::spec::Spec;

/// Catches a new bound on an existing type parameter, matched by name.
///
/// Old: `public class Box<T>`. New: `public class Box<T> where T : IDisposable`.
///
/// Why it breaks users: an existing `Box<Stream>` or `Box<int>` no longer satisfies the constraint.
///
/// Exceptions: a bound that was already present, and type parameters whose count or names change
/// (those are reported by `TYPE_PARAMETERS_CHANGED`).
pub(crate) struct TypeConstraintAdded;

impl Spec for TypeConstraintAdded {
    const ID: &'static str = "TYPE_CONSTRAINT_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str =
        "{kind} {symbol} added a constraint to the type parameter {type_param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if o.type_params.len() != n.type_params.len() {
                continue;
            }
            for (before, after) in o.type_params.iter().zip(&n.type_params) {
                if before.name != after.name {
                    continue;
                }
                let added = after.bounds.iter().any(|b| !before.bounds.contains(b));
                if added {
                    out.push(n.hit(vec![("type_param", after.name.clone())]));
                }
            }
        }
        out
    }
}

/// Flags a symbol whose type parameter names or count change.
///
/// Old: `public class Box<T>`. New: `public class Box<TItem>`.
///
/// Why it needs review: a rename alone is harmless to callers, while an added or removed type
/// parameter changes how the type is written and may break every use.
///
/// Exceptions: symbols whose type parameter names are the same on both sides.
pub(crate) struct TypeParametersChanged;

impl Spec for TypeParametersChanged {
    const ID: &'static str = "TYPE_PARAMETERS_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed its type parameters";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let names = |m: &Member| {
            m.type_params
                .iter()
                .map(|t| t.name.clone())
                .collect::<Vec<_>>()
        };
        common(old, new)
            .into_iter()
            .filter(|(o, n)| names(o) != names(n))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}
