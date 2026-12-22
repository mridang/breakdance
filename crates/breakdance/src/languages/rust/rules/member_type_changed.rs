//! Breakage rule `MEMBER_TYPE_CHANGED`.

use super::facts::{Transition, same_member_type};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public field, constant or static changed its written type.
///
/// Example: `pub count: u32` becomes `pub count: u64`.
///
/// Why it breaks: reads and writes that used the old type no longer type-check.
///
/// Exceptions: changes where either snapshot records no written type, and a field whose type only
/// differs because its container renamed a type parameter in place: `GS<T>(pub T)` that became
/// `GS<U>(pub U)` keeps the same type.
pub struct MemberTypeChanged;

impl Compare for MemberTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["field", "constant", "variable"])
            .into_iter()
            .filter_map(|p| {
                let container = p.new.parent().and_then(|name| change.head().get(name));
                let was = p.old.parent().and_then(|name| change.base().get(name));
                let (before, after) = (p.old.type_text(), p.new.type_text());
                if same_member_type(was, container, before.unwrap_or(""), after.unwrap_or("")) {
                    return None;
                }
                Transition::between(None, before, after)
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}
