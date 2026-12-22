//! ENUM_CONST_ADDED: a regular enum becomes a `const enum`.

use super::prelude::*;

/// ENUM_CONST_ADDED: a regular enum becomes a `const enum`.
///
/// Example: old `export enum Region { Eu }`, new `export const enum Region { Eu }`.
/// Why: a const enum leaves no object at run time, so `Object.keys(Region)`, reverse lookups and
/// any use as a value stop working, and a build that cannot inline it fails.
/// Exceptions: members that are not enums, and an enum whose `const` label did not change.
pub struct EnumConstAdded;

impl Compare for EnumConstAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_CONST_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{symbol} became a const enum",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            let enums = pair.both_are(Group::Enum);
            let changed = pair.gained_word("const");
            (enums && changed).then(|| pair.new.hit("const").modifier("const"))
        })
    }
}
