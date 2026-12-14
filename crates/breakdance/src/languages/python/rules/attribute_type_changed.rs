//! ATTRIBUTE_TYPE_CHANGED: a public class or instance attribute changes its annotation.

use super::prelude::*;

/// Catches a public class or instance attribute whose annotation changes to a different type text.
/// Old: `class C: a: int`; new: `class C: a: str`.
/// Readers and writers that relied on the old type no longer type-check.
/// Exceptions: widening the old annotation to `| None` or `Optional[...]`, and an annotation
/// present on one side only.
pub struct AttributeTypeChanged;

impl Compare for AttributeTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "ATTRIBUTE_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "attribute {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let py = PyChange::of(change);
        py.pairs()
            .into_iter()
            .filter(|pair| pair.is_attribute() && py.in_class(pair))
            .filter_map(|pair| {
                let (from, to) = (pair.old.type_text()?, pair.new.type_text()?);
                let change = Annotation::between(from, to)?;
                (!change.widens())
                    .then(|| Hit::about(pair.new, format!("{from} -> {to}")).change(from, to))
            })
            .collect()
    }
}
