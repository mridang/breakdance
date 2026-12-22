//! The Dart rule that a public declaration the old snapshot had is gone from the new one.

use super::prelude::*;

/// A public declaration that the old snapshot had and the new snapshot no longer has, matched by
/// qualified name.
///
/// Example: `class Session` is public in version 1 and removed in version 2. Code that names it
/// stops compiling. Object members such as `toString` are exempt, because removing an override
/// leaves the inherited member in place. An enum's constructors are exempt, because an enum
/// cannot be constructed outside its library. A member of a removed declaration is told by the
/// declaration's own finding. A member that a supertype of the class now provides, such as a
/// mixin the class applies, is exempt, because callers keep working. So is a generative
/// constructor of a class that became sealed, which the row for `sealed` accounts for.
pub struct ObjectDeclarationRemoved;

impl ObjectDeclarationRemoved {
    /// Members `Object` already declares.
    const OBJECT_MEMBERS: [&'static str; 5] =
        ["toString", "hashCode", "==", "runtimeType", "noSuchMethod"];
}

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let dart = DartChange::of(change);
        let removed = dart.old_public().into_iter().filter(|s| {
            let enum_ctor = s.is_kind(SymbolKind::Constructor)
                && dart
                    .base()
                    .parent_of(s)
                    .is_some_and(|p| p.is_kind(SymbolKind::Enum));
            let with_owner = dart
                .base()
                .parent_of(s)
                .is_some_and(|p| !dart.head().declares(p.qualified()));
            !dart.head().declares(s.qualified())
                && !with_owner
                && !Self::OBJECT_MEMBERS.contains(&s.name())
                && !enum_ctor
                && !DartChange::provided_by_supertype(change, s)
                && !DartChange::sealed_away(change, s)
        });
        Hit::distinct(removed.map(Hit::at).collect())
    }
}
