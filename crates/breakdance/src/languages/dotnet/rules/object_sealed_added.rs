//! The breakage rule for an API symbol that becomes sealed.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches an API symbol that becomes `sealed`.
///
/// Old: `public class Client`. New: `public sealed class Client`.
///
/// Why it breaks users: any subclass of `Client` no longer compiles.
///
/// Exceptions: symbols that were already sealed, and symbols that were not API on the old side.
pub struct ObjectSealedAdded;

impl Compare for ObjectSealedAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_SEALED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became sealed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.gained_modifier("sealed"))
            .map(|pair| Hit::at(pair.new).modifier("sealed"))
            .collect()
    }
}
