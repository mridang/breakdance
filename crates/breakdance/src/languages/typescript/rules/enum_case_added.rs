//! ENUM_CASE_ADDED: a member is added to an enum that exists on both sides.

use super::prelude::*;

/// ENUM_CASE_ADDED: a member is added to an enum that exists on both sides.
///
/// Example: old `export enum Region { Eu, Us }`, new `export enum Region { Eu, Us, Ap }`.
/// Why: a value typed as the old members, such as `const n: Region.Eu | Region.Us = m`, stops
/// compiling once the enum has a member it does not cover (TS2322), and an exhaustive switch
/// over the enum must handle the new member.
/// Exceptions: a member that the old enum already had, and members of an enum that is not an enum
/// on both sides.
pub struct EnumCaseAdded;

impl Compare for EnumCaseAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_CASE_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "{symbol} was added as a new enum member",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let (old, new) = (change.old(), change.new());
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
