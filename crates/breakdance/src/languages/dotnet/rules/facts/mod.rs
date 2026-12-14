//! The facts that only the .NET rules read: which symbols are API, how far they reach, how a
//! parameter is passed, and what a change obliges others to provide. Everything else comes from
//! the shared rules core.

pub(crate) mod api;
pub(crate) mod member;
pub(crate) mod param;
pub(crate) mod reach;
pub(crate) mod widen;

use crate::ir::rules::core::type_param::TypeParam;

/// The text a message prints for a type that the snapshot does not record.
pub(crate) const NONE: &str = "<none>";

/// The text a finding's fields show for a side that has no value, such as a missing return type.
pub(crate) const ABSENT: &str = "(none)";

/// A type parameter as a finding shows it: its name, then its bounds after a colon when it has any.
pub(crate) fn describe_type_param(param: &TypeParam) -> String {
    if param.bounds().is_empty() {
        param.name().to_string()
    } else {
        format!("{}: {}", param.name(), param.bounds().join(", "))
    }
}
