//! ENUM_CONST_REMOVED: a `const enum` becomes a regular enum.

use super::prelude::*;

/// ENUM_CONST_REMOVED: a `const enum` becomes a regular enum.
///
/// Example: old `export const enum Region { Eu }`, new `export enum Region { Eu }`.
/// Why: the enum now emits an object at run time, which is safe for callers, but a value that was
/// inlined is now read from it and the output changes, so it is worth a look.
/// Exceptions: members that are not enums, and an enum whose `const` label did not change.
pub struct EnumConstRemoved;

impl Compare for EnumConstRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_CONST_REMOVED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "{symbol} is no longer a const enum",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            let enums = pair.both_are(Group::Enum);
            let changed = pair.lost_word("const");
            (enums && changed).then(|| pair.new.hit("const").modifier("const"))
        })
    }
}
