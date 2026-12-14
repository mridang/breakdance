//! The ANNOTATION_ELEMENT_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public annotation type that gains an element with no default value.
/// Example: `@interface Tag { int priority() default 0; }` gains `String name();`.
/// It breaks users because every use of the annotation that does not set the new element stops
/// compiling, and a use that is compiled against the old annotation fails at run time.
/// Exceptions: elements with a default value, which every existing use still compiles without, and
/// members of an annotation type that was not public before.
pub struct AnnotationElementAdded;

impl Compare for AnnotationElementAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ANNOTATION_ELEMENT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberAdded],
        message: "{kind} {symbol} gained a required element",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["annotation"])
            .into_iter()
            .filter(|m| m.symbol.is_kind(SymbolKind::Method) && m.symbol.value_text().is_none())
            .map(|m| m.hit())
            .collect()
    }
}
