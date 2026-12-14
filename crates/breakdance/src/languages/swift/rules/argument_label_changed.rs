//! The label rule: the call-site label of a callable's argument changes at a position.

use super::prelude::*;

/// ARGUMENT_LABEL_CHANGED catches a public callable whose call-site label at a parameter position
/// is renamed, removed to `_`, or added to a required parameter.
///
/// Old: `func move(to x: Int)`. New: `func move(by x: Int)`. Calls written `move(to: 1)` stop
/// compiling, although the parameter list has the same length and types.
///
/// It breaks users because Swift matches each labelled argument by its label, so a call written for
/// the old label fails. Labels are compared by position, but a label that is still declared
/// somewhere in the new list is not reported, so an optional parameter inserted before a label does
/// not count. A label added to a parameter with a default value is not reported either.
pub struct ArgumentLabelChanged;

impl Compare for ArgumentLabelChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "ARGUMENT_LABEL_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterRenamed],
        message: "public {symbol} parameter {name} label changed from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let old_labels = pair.old.labels().unwrap_or_default();
            let new_labels = pair.new.labels().unwrap_or_default();
            pair.old
                .params()
                .iter()
                .filter_map(|param| {
                    let at = usize::try_from(param.position()).ok()?;
                    let (from, to) = (old_labels.get(at)?, new_labels.get(at)?);
                    let current = pair.new.parameter_at(param.position())?;
                    let breaking = if from == to {
                        false
                    } else if from != "_" {
                        !new_labels.iter().any(|label| label == from)
                    } else {
                        !current.is_optional()
                    };
                    breaking.then(|| {
                        Hit::at(pair.new)
                            .parameter(current.name())
                            .change(from.as_str(), to.as_str())
                            .with("name", current.name())
                            .with("from", from.as_str())
                            .with("to", to.as_str())
                    })
                })
                .collect::<Vec<_>>()
        })
    }
}
