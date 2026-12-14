//! The breakage rule for a field or property whose declared type changes.

use super::facts::api::Api;
use super::facts::member::Member;
use super::facts::widen::argument_widens;
use super::facts::{ABSENT, NONE};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;
use crate::ir::vocab::SymbolKind;

/// Flags a field or property whose declared type text changes.
///
/// Old: `public int Count { get; }`. New: `public long Count { get; }`.
///
/// Why it breaks users: code that reads the member into the old type stops compiling when the type
/// widens, because a `long` does not convert back to an `int`, and code that writes to it stops
/// compiling when the type narrows.
///
/// Exceptions: symbols whose type text is the same on both sides, and a write-only property whose
/// type widens, since every value of the old type still converts to the new one.
pub struct MemberTypeChanged;

impl Compare for MemberTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "{kind} {symbol} changed type from {old} to {new}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| {
                let writes_only =
                    pair.new.is_write_only() && pair.new.is_kind(SymbolKind::Property);
                let widens = argument_widens(
                    pair.old.type_text().unwrap_or(""),
                    pair.new.type_text().unwrap_or(""),
                );
                pair.type_changed() && !(writes_only && widens)
            })
            .map(|pair| {
                Hit::at(pair.new)
                    .with("old", pair.old.type_text().unwrap_or(NONE))
                    .with("new", pair.new.type_text().unwrap_or(NONE))
                    .change(
                        pair.old.type_text().unwrap_or(ABSENT),
                        pair.new.type_text().unwrap_or(ABSENT),
                    )
            })
            .collect()
    }
}
