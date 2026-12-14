//! The Dart rule that a named parameter is renamed in place.

use super::prelude::*;

/// NAMED_PARAMETER_RENAMED catches a shared callable whose named parameter is gone by name while
/// another parameter still sits at its position.
///
/// Example: `void open({bool animate})` becomes `void open({bool smooth})`. Callers that pass
/// `animate:` stop compiling, although the parameter at the same position still exists.
///
/// It breaks users because named arguments bind by name, so a rename breaks every named call.
/// Exceptions: a named parameter with no parameter left at its position is a removal, which
/// PARAMETER_DECLARATION_REMOVED reports, and a named parameter that keeps its name is never
/// reported here.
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
            pair.old
                .params()
                .iter()
                .filter(|p| p.is_named() && pair.new.param_named(p.name()).is_none())
                .filter_map(|p| {
                    let after = pair.new.parameter_at(p.position())?;
                    Some(Hit::about(pair.new, p.name().to_string()).change(p.name(), after.name()))
                })
                .collect::<Vec<_>>()
        })
    }
}
