//! The breakage rule for an API symbol that keeps its name but changes its kind.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches an API symbol that keeps its qualified name but changes its kind word.
///
/// Old: `public class Client`. New: `public interface Client`.
///
/// Why it breaks users: code that instantiates the type, inherits from it or uses it in the
/// other role no longer compiles.
///
/// Exceptions: a symbol whose kind word is the same on both sides, and symbols that are not API.
pub struct ObjectKindChanged;

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "{kind} {symbol} changed kind to {new_kind}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.old.display_kind() != pair.new.display_kind())
            .map(|pair| {
                Hit::at(pair.new)
                    .with_kind(pair.old.display_kind())
                    .with("new_kind", pair.new.display_kind())
                    .change(pair.old.display_kind(), pair.new.display_kind())
            })
            .collect()
    }
}
