//! The INTERFACE_TYPE_SET_NARROWED rule: a Go constraint interface admits fewer types than before.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;
use std::collections::BTreeSet;

/// Breaking rule: a public interface that lists type terms, such as `~int | ~string`, lost a term
/// or gained a line of terms that further restricts it.
///
/// It reads each line of terms as a union, and the lines of one interface as an intersection. The
/// interface is reported when a line of the old interface has a term the new line at the same
/// position no longer has, or the new interface has more lines than the old one.
///
/// Example: `Number` was `~int | ~string` and is now `~int`. The rule reports `public
/// example.com/lib.Number type set ~int | ~string -> ~int`.
///
/// It breaks users because every instantiation with a type that only the dropped term admitted
/// stops compiling.
///
/// Exceptions: an interface that gains terms, or drops a line of terms, admits more types and is
/// not reported. golang.org/x/exp/apidiff does not report this change either.
pub struct InterfaceTypeSetNarrowed;

impl Compare for InterfaceTypeSetNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_TYPE_SET_NARROWED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeGenericsChanged],
        message: "public {symbol} changed its {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_interface() && pair.new.is_interface())
            .filter(|pair| narrowed(&lines(pair.old), &lines(pair.new)))
            .map(|pair| {
                let (before, after) = (text(pair.old), text(pair.new));
                Hit::about(pair.new, format!("type set {before} -> {after}")).change(before, after)
            })
            .collect()
    }
}

/// The lines of terms of the interface, each as its set of terms.
fn lines(symbol: &Symbol) -> Vec<BTreeSet<String>> {
    text(symbol)
        .split(" ; ")
        .filter(|line| !line.is_empty())
        .map(|line| line.split('|').map(|t| t.trim().to_string()).collect())
        .collect()
}

/// The type set of the interface as written, lines joined by ` ; `, or an empty string.
pub(crate) fn text(symbol: &Symbol) -> String {
    symbol
        .shape()
        .attribute("ext.typeSet")
        .and_then(|raw| serde_json::from_str::<String>(raw).ok())
        .unwrap_or_default()
}

/// Whether the new lines admit fewer types than the old ones. An interface with no old lines had no
/// type set and is left to the rules that compare its kind.
fn narrowed(old: &[BTreeSet<String>], new: &[BTreeSet<String>]) -> bool {
    !old.is_empty()
        && (new.len() > old.len()
            || old
                .iter()
                .zip(new)
                .any(|(before, after)| !before.is_subset(after)))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "interface_type_set_narrowed.test.rs"]
mod tests;
