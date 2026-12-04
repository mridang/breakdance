//! Rules for fields that become readonly or change their constant value.

use crate::ir::rule::Severity;
use crate::ir::vocab::SymbolKind;
use crate::languages::dotnet::rules::compare::common;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Catches a field that gains the `readonly` modifier.
///
/// Old: `public int Count;`. New: `public readonly int Count;`.
///
/// Why it breaks users: assignments to the field from outside the type no longer compile.
///
/// Exceptions: fields that were already readonly, and non-field symbols.
pub(crate) struct ReadonlyAdded;

impl Spec for ReadonlyAdded {
    const ID: &'static str = "READONLY_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} became readonly";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| {
                n.kind == Some(SymbolKind::Field) && !o.has("readonly") && n.has("readonly")
            })
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

/// Catches a `const` field whose written value changes.
///
/// Old: `public const int Version = 1;`. New: `public const int Version = 2;`.
///
/// Why it breaks users: `const` values are copied into the callers at compile time, so callers
/// built against the old value keep using it until they are rebuilt.
///
/// Exceptions: constants whose value text is the same on both sides, and constants where one side
/// carries no value.
pub(crate) struct ConstantValueChanged;

impl Spec for ConstantValueChanged {
    const ID: &'static str = "CONSTANT_VALUE_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed its constant value";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| {
                n.has("const") && matches!((&o.value, &n.value), (Some(a), Some(b)) if a != b)
            })
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}
