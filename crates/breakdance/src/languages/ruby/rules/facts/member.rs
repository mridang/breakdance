//! What the Ruby rules ask of one symbol beyond what the shared core answers: its kind group, its
//! access rank, its scope separator, whether it is read-only, and its superclass.

use crate::ir::load::map_modifier;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};

/// The kinds that take parameters: methods and constructors.
pub(crate) const CALLABLE: [SymbolKind; 2] = [SymbolKind::Method, SymbolKind::Constructor];

/// The kinds a class can lose or move between scopes: methods and properties.
pub(crate) const MEMBERS: [SymbolKind; 2] = [SymbolKind::Method, SymbolKind::Property];

/// The kinds that hold members: classes and modules.
const NAMESPACES: [SymbolKind; 2] = [SymbolKind::Class, SymbolKind::Mixin];

/// The Ruby facts of a symbol.
pub(crate) trait Member {
    /// Whether the symbol is of one of `kinds`.
    fn is_any(&self, kinds: &[SymbolKind]) -> bool;

    /// Whether the symbol is public.
    fn is_public(&self) -> bool;

    /// Whether the symbol is protected.
    fn is_protected(&self) -> bool;

    /// Whether the symbol is private.
    fn is_private(&self) -> bool;

    /// The kind of a class or a module, and nothing for any other symbol.
    fn namespace_kind(&self) -> Option<SymbolKind>;

    /// Access level as a rank in order of width: public, protected, private. Internal has no place
    /// in the order, so it has no rank.
    fn rank(&self) -> Option<u8>;

    /// The separator between the class and the member in the qualified name: `#` for an instance
    /// member and `.` for a singleton one.
    fn separator(&self) -> Option<&str>;

    /// Whether the symbol carries the readonly modifier, however the source spelled it.
    fn is_readonly(&self) -> bool;

    /// The superclass recorded on this class, as its name. `Object` and an empty value mean none.
    fn superclass(&self) -> Option<String>;
}

impl Member for Symbol {
    fn is_any(&self, kinds: &[SymbolKind]) -> bool {
        kinds.iter().any(|&kind| self.is_kind(kind))
    }

    fn is_public(&self) -> bool {
        self.visibility() == Some(Visibility::Public)
    }

    fn is_protected(&self) -> bool {
        self.visibility() == Some(Visibility::Protected)
    }

    fn is_private(&self) -> bool {
        self.visibility() == Some(Visibility::Private)
    }

    fn namespace_kind(&self) -> Option<SymbolKind> {
        NAMESPACES.into_iter().find(|&kind| self.is_kind(kind))
    }

    fn rank(&self) -> Option<u8> {
        match self.visibility()? {
            Visibility::Public => Some(2),
            Visibility::Protected => Some(1),
            Visibility::Private => Some(0),
            Visibility::Internal => None,
        }
    }

    fn separator(&self) -> Option<&str> {
        let rest = self.qualified().strip_prefix(self.parent()?)?;
        rest.strip_suffix(self.name())
    }

    fn is_readonly(&self) -> bool {
        self.shape()
            .modifiers()
            .iter()
            .any(|word| map_modifier(word) == Some(Modifier::Readonly))
    }

    fn superclass(&self) -> Option<String> {
        let text = self.shape().attribute("ext.superclass")?;
        let name = serde_json::from_str::<String>(text).ok()?;
        (!name.is_empty() && name != "Object").then_some(name)
    }
}
