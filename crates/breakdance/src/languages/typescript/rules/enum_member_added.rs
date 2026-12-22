//! ENUM_MEMBER_ADDED: a member is added to an enum that exists on both sides.

use super::prelude::*;

/// ENUM_MEMBER_ADDED: a member is added to an enum that exists on both sides.
///
/// Example: old `export enum Region { Eu, Us }`, new `export enum Region { Eu, Us, Ap }`.
/// Why: only code that checks a switch over the enum for exhaustiveness, or that types a value as
/// the old members alone, stops compiling, so it is for review and not breaking.
/// Exceptions: a member that the old enum already had, and members of an enum that is not an enum
/// on both sides.
pub struct EnumMemberAdded;

impl Compare for EnumMemberAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_MEMBER_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "{symbol} was added as a new enum member",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let (old, new) = (change.base(), change.head());
        let old_paths = Paths::of(old);
        let (old_enums, new_enums) = (
            old.groups_named(|g| g == Group::Enum),
            new.groups_named(|g| g == Group::Enum),
        );
        let added = new.symbols().iter().filter(|m| {
            let container = m.container();
            m.group() == Some(Group::EnumCase)
                && m.is_declared_public()
                && !container.is_empty()
                && !old_paths.has(container, m.name())
                && new_enums.contains(container)
                && old_enums.contains(container)
        });
        Hit::first_per_detail(added.map(|m| m.hit("")).collect())
    }
}
