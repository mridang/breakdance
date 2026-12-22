//! The STRUCT_NOT_COMPARABLE rule: a public Go struct that could be compared with `==` no longer can.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// How many named types deep the comparability check follows a field's type.
const DEPTH: usize = 8;

/// Breaking rule: a public struct that was comparable is no longer, because a field now has a type
/// Go cannot compare.
///
/// It catches a public struct that the old snapshot shows as comparable and the new one shows with a
/// field whose type is a slice, a map or a function, or a struct or array that holds one, directly
/// or through a named type the snapshot declares. The finding names the first such field.
///
/// Example: `Tag` had `Key string` and gains `Tags []string`. The rule reports `public
/// example.com/lib.Tag can no longer be compared: field Tags has type []string`.
///
/// It breaks users because `a == b` and map keys of the struct type no longer compile.
///
/// Exceptions: a field whose type the snapshot does not declare is taken as comparable, so the rule
/// stays silent rather than guessing, and a struct that was already not comparable is not reported.
pub struct StructNotComparable;

impl Compare for StructNotComparable {
    const SPEC: RuleSpec = RuleSpec {
        id: "STRUCT_NOT_COMPARABLE",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ModifierRemoved],
        message: "public {symbol} can no longer be compared: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.source_kind() == "struct")
            .filter(|pair| pair.new.source_kind() == "struct")
            .filter(|pair| first_incomparable(change.base(), pair.old).is_none())
            .filter_map(|pair| {
                first_incomparable(change.head(), pair.new)
                    .map(|detail| Hit::about(pair.new, detail).modifier("comparable"))
            })
            .collect()
    }
}

/// The first field of the struct that makes it incomparable, as `field N has type T`.
fn first_incomparable(side: &Side, owner: &Symbol) -> Option<String> {
    side.children(owner.qualified())
        .into_iter()
        .filter(|symbol| symbol.source_kind() == "field")
        .find(|field| !comparable(side, field.written_type(), DEPTH))
        .map(|field| format!("field {} has type {}", field.name(), field.written_type()))
}

/// Whether a value of the written type `text` can be compared with `==`, as far as the snapshot
/// shows. Slices, maps and functions cannot. An array, a struct or a named type of the snapshot can
/// only if its parts can, and a type the snapshot does not declare is taken as comparable.
fn comparable(side: &Side, text: &str, depth: usize) -> bool {
    let text = text.trim();
    if depth == 0 || text.starts_with('*') || text.starts_with("chan") {
        return true;
    }
    if text.starts_with("[]") || text.starts_with("map[") {
        return false;
    }
    if text.starts_with("func(") || text.starts_with("func ") {
        return false;
    }
    if let Some(rest) = text.strip_prefix('[') {
        return rest
            .split_once(']')
            .is_none_or(|(_, element)| comparable(side, element, depth - 1));
    }
    let name = text.split('[').next().unwrap_or(text);
    match side.get(name) {
        Some(symbol) if symbol.source_kind() == "struct" => side
            .children(symbol.qualified())
            .into_iter()
            .filter(|field| field.source_kind() == "field")
            .all(|field| comparable(side, field.written_type(), depth - 1)),
        Some(symbol) if symbol.source_kind() == "type_alias" => {
            comparable(side, symbol.written_type(), depth - 1)
        }
        _ => true,
    }
}
