//! The ANNOTATION_ELEMENT_DEFAULT_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public annotation element that no longer has a default value.
/// Example: `String name() default "x";` becomes `String name();`.
/// It breaks users because every use of the annotation that left the element out stops compiling.
/// Exceptions: an element that keeps a default, even a different one, which is a value change, and
/// an element whose annotation type was not public before.
pub struct AnnotationElementDefaultRemoved;

impl Compare for AnnotationElementDefaultRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "ANNOTATION_ELEMENT_DEFAULT_REMOVED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueRemoved],
        message: "{kind} {symbol} no longer has a default value",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Method],
            |pair| pair.old.value_text().is_some() && pair.new.value_text().is_none(),
            |hit, pair| hit.before(pair.old.value_text().unwrap_or("(none)")),
        )
    }
}
