//! The TYPE_DEFINITION_BECAME_ALIAS rule: a public Go defined type became an alias.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Review rule: a public type that was declared as `type T U` is declared as `type T = U` now.
///
/// Example: `DefinedToAlias` was `type DefinedToAlias int` and is `type DefinedToAlias = int`. The
/// rule reports `public example.com/lib.DefinedToAlias changed type: defined type int -> alias of
/// int`.
///
/// Code that only uses the type keeps compiling, but the type no longer has a method set of its
/// own, so methods declared on it elsewhere cannot stay, a type switch that lists both the type and
/// `U` no longer compiles, and `%T` prints another name. golang.org/x/exp/apidiff does not report
/// this change, so a person should judge it.
///
/// Exceptions: an alias that stays an alias, and a defined type that stays defined, are not
/// reported. The opposite direction is MEMBER_TYPE_CHANGED.
pub struct TypeDefinitionBecameAlias;

impl Compare for TypeDefinitionBecameAlias {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_DEFINITION_BECAME_ALIAS",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.same_source_kind() && pair.old.source_kind() == "type_alias")
            .filter(|pair| pair.old.has_modifier("defined") && pair.new.has_modifier("alias"))
            .map(|pair| {
                let before = format!("defined type {}", pair.old.written_type());
                let after = format!("alias of {}", pair.new.written_type());
                Hit::about(pair.new, format!("{before} -> {after}")).change(before, after)
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_definition_became_alias.test.rs"]
mod tests;
