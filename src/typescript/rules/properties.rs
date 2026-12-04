//! Property rules: a property gains `readonly`, an optional interface member becomes required, or a
//! type changes.

use super::group::Group;
use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::grouped;
use super::side::Side;

/// The properties that gain `readonly` on the new side.
fn readonly_added(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            *go == Group::Property && *gn == Group::Property && n.readonly && !o.readonly
        })
        .map(|(_, n, _, _)| hit(n, "readonly"))
        .collect()
}

/// The optional members of an interface that are required on the new side.
fn optional_to_required(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, _, _)| o.optional && !n.optional)
        .filter(|(_, n, _, _)| {
            let parent = n.row.parent_name.as_deref().unwrap_or("");
            new.by_qualified.get(parent).is_some_and(|ids| {
                ids.iter()
                    .any(|&i| new.members[i].group == Some(Group::Interface))
            })
        })
        .map(|(_, n, _, _)| hit(n, "optional -> required"))
        .collect()
}

/// The properties whose declared type text differs on both sides.
fn property_type_changed(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| *go == Group::Property && *gn == Group::Property)
        .filter_map(|(o, n, _, _)| match (&o.ty, &n.ty) {
            (Some(a), Some(b)) if a != b => Some(hit(n, format!("{a} -> {b}"))),
            _ => None,
        })
        .collect()
}

ts_rule!(
    /// READONLY_ADDED: an existing property gains `readonly`.
    ///
    /// Example: old `name: string;`, new `readonly name: string;`.
    /// Why: assignments to the property stop compiling.
    /// Exceptions: a property that was already readonly, and members that are not properties.
    ReadonlyAdded,
    "READONLY_ADDED",
    "{symbol} became readonly",
    readonly_added
);

ts_rule!(
    /// PROPERTY_OPTIONAL_TO_REQUIRED: an optional interface member becomes required.
    ///
    /// Example: old `interface Opts { retries?: number }`, new `interface Opts { retries: number
    /// }`.
    /// Why: object literals that omit the member, and every implementer, stop compiling.
    /// Exceptions: optional members of classes, which the rule does not compare.
    PropertyOptionalToRequired,
    "PROPERTY_OPTIONAL_TO_REQUIRED",
    "{symbol} became required",
    optional_to_required
);

ts_rule!(
    /// PROPERTY_TYPE_CHANGED: a property's declared type text changed.
    ///
    /// Example: old `count: number;`, new `count: string;`.
    /// Why: reads and writes that used the old type stop compiling.
    /// Exceptions: a property that declares no type on one side is not compared.
    PropertyTypeChanged,
    "PROPERTY_TYPE_CHANGED",
    "{symbol} property type changed: {detail}",
    property_type_changed
);
