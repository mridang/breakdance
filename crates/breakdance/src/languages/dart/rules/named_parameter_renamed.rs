//! The Dart rule that a named parameter is renamed in place.

use super::prelude::*;

/// NAMED_PARAMETER_RENAMED catches a named parameter that another one replaced in place (see
/// `SymbolPair::renamed_keywords`).
///
/// Example: `void open({bool animate})` becomes `void open({bool smooth})`. Callers that pass
/// `animate:` stop compiling, although the parameter at the same position still exists.
///
/// It breaks users because named arguments bind by name, so a rename breaks every named call.
/// Exceptions: a named parameter that is gone without a replacement is a removal, which
/// PARAMETER_DECLARATION_REMOVED reports.
pub struct NamedParameterRenamed;

impl Compare for NamedParameterRenamed {
    const SPEC: RuleSpec = RuleSpec {
        id: "NAMED_PARAMETER_RENAMED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterRenamed],
        message: "public {symbol} renamed or removed the named parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            pair.renamed_keywords()
                .into_iter()
                .map(|(old, new)| {
                    Hit::about(pair.new, old.name().to_string()).change(old.name(), new.name())
                })
                .collect::<Vec<_>>()
        })
    }
}
