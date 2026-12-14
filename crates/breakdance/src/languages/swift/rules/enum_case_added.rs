//! The enum case rule: a public enum gains a case that the old snapshot did not have.

use super::prelude::*;

/// ENUM_CASE_ADDED catches a new case on a public enum that is public on both sides.
///
/// Old: `public enum Mode { case fast }`. New: `public enum Mode { case fast, slow }`. A `switch`
/// over `Mode` with no `default` stops compiling, and an exhaustive client breaks at run time.
///
/// It breaks users because every exhaustive switch over the enum must now handle the new case.
/// Exceptions: a case that the old snapshot already had is not reported, and an enum that is not
/// public on both sides is skipped.
pub struct EnumCaseAdded;

impl Compare for EnumCaseAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_CASE_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "public {kind} {symbol} was added as a new enum case",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.added_to(SymbolKind::Enum, |case| {
            case.is_kind(SymbolKind::EnumMember)
        })
    }
}
