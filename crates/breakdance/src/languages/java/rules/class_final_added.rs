//! The CLASS_FINAL_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::Visibility;

/// Catches a public class that gains the final modifier.
/// Example: `public class Base {}` becomes `public final class Base {}`.
/// It breaks users because every subclass of the class stops compiling.
/// Exceptions: a class that was already final, and a class that became a record, whose `final`
/// is part of the kind change CLASS_KIND_CHANGED reports. A class whose page documents no public
/// or protected constructor is not reported either: javadoc leaves out the private and
/// package-private constructors, and shows the implicit public one of a class that declares none,
/// so code outside the package could not extend such a class before.
pub struct ClassFinalAdded;

impl ClassFinalAdded {
    /// Whether the old page documents a public or protected constructor, the only kind that code
    /// outside the class can reach to extend it.
    pub(crate) fn extensible(change: &Change, class: &Symbol) -> bool {
        change
            .base()
            .children(class.qualified())
            .into_iter()
            .any(|member| {
                member.is_kind(SymbolKind::Constructor)
                    && matches!(
                        member.visibility(),
                        Some(Visibility::Public | Visibility::Protected)
                    )
            })
    }
}

impl Compare for ClassFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {kind} {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_types(
            SymbolKind::Class,
            |pair| {
                pair.gained_modifier("final")
                    && !pair.old.changed_kind(pair.new)
                    && Self::extensible(change, pair.old)
            },
            |hit, _| hit.modifier("final"),
        )
    }
}
