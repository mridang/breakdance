//! The PHP rule CLASS_TO_INTERFACE: A class becomes an interface under the same name.

use super::prelude::*;

/// A class changes kind and becomes an interface under the same name.
///
/// Example: `class Repo` is redeclared as `interface Repo`.
///
/// Breaks users because `new Repo()` and `extends Repo` no longer compile.
///
/// Exceptions: none; the reported kind is the new one.
pub struct ClassToInterface;

impl Compare for ClassToInterface {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_TO_INTERFACE",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "class {symbol} became an {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became(SymbolKind::Class, SymbolKind::Interface)
    }
}
