//! One symbol of a snapshot, with the facts the .NET rules compare.

use super::hit::Hit;
use super::param::Param;
use super::reach::Reach;
use super::side::Side;
use super::type_param::TypeParam;
use super::type_ref::TypeRef;
use crate::ir::vocab::{SymbolKind, Visibility};
use std::collections::BTreeSet;

/// One symbol as the rules compare it. Symbols are matched across the two sides by `qualified`.
#[derive(Debug, Clone)]
pub(crate) struct Member {
    /// The qualified name, which is how the two sides are matched.
    pub(crate) qualified: String,
    /// The symbol kind, when the snapshot maps it to one.
    pub(crate) kind: Option<SymbolKind>,
    /// The kind word a message prints: the SCIP name, or the raw word when the kind is unknown.
    pub(crate) kind_word: String,
    /// The access level, when the snapshot records one.
    pub(crate) visibility: Option<Visibility>,
    /// Whether the symbol is hidden from consumers, for example by `EditorBrowsable(Never)`.
    pub(crate) internal: bool,
    /// The qualified name of the enclosing symbol, when there is one.
    pub(crate) parent: Option<String>,
    /// The source file of the symbol, when the snapshot has one.
    pub(crate) file: Option<String>,
    /// The source line of the symbol, when the snapshot has one.
    pub(crate) line: Option<i64>,
    /// Raw modifier keywords as the language wrote them (`abstract`, `static`, `sealed`, ...).
    pub(crate) modifiers: BTreeSet<String>,
    /// The declared type of a field or property.
    pub(crate) ty: TypeRef,
    /// `None` when the symbol has no signature; `Some(returns)` when it has one.
    pub(crate) signature: Option<TypeRef>,
    /// The parameters of a callable symbol, in position order.
    pub(crate) params: Vec<Param>,
    /// The supertype relations as (relation, type text) pairs, such as `extends` or `implements`.
    pub(crate) supertypes: BTreeSet<(String, String)>,
    /// The type parameters of a generic symbol, in position order.
    pub(crate) type_params: Vec<TypeParam>,
    /// Visibility word of a property's setter, `None` when there is no setter.
    pub(crate) setter: Option<String>,
    /// Written value of a symbol that carries one (a `const` field).
    pub(crate) value: Option<String>,
}

impl Member {
    /// Public or protected and not hidden: part of the API a consumer can call.
    pub(crate) fn is_api(&self) -> bool {
        matches!(
            self.visibility,
            Some(Visibility::Public | Visibility::Protected)
        ) && !self.internal
    }

    /// Public and not hidden.
    pub(crate) fn is_public_api(&self) -> bool {
        self.visibility == Some(Visibility::Public) && !self.internal
    }

    /// Protected and not hidden.
    pub(crate) fn is_protected_api(&self) -> bool {
        self.visibility == Some(Visibility::Protected) && !self.internal
    }

    /// Whether the member carries the modifier keyword.
    pub(crate) fn has(&self, word: &str) -> bool {
        self.modifiers.contains(word)
    }

    /// Whether the member is `static`.
    pub(crate) fn is_static(&self) -> bool {
        self.has("static")
    }

    /// Whether the member is `abstract`.
    pub(crate) fn is_abstract(&self) -> bool {
        self.has("abstract")
    }

    /// Whether the member is `virtual`.
    pub(crate) fn is_virtual(&self) -> bool {
        self.has("virtual")
    }

    /// Whether the member is `override`.
    pub(crate) fn is_override(&self) -> bool {
        self.has("override")
    }

    /// Whether the member is `const`.
    pub(crate) fn is_const(&self) -> bool {
        self.has("const")
    }

    /// Whether the symbol is a field.
    pub(crate) fn is_field(&self) -> bool {
        self.kind == Some(SymbolKind::Field)
    }

    /// Whether the symbol is an interface.
    pub(crate) fn is_interface(&self) -> bool {
        self.kind == Some(SymbolKind::Interface)
    }

    /// Whether the symbol is something a consumer calls and an implementer must provide.
    pub(crate) fn is_callable(&self) -> bool {
        matches!(
            self.kind,
            Some(
                SymbolKind::Method
                    | SymbolKind::Property
                    | SymbolKind::Event
                    | SymbolKind::Subscript
            )
        )
    }

    /// Whether a property's setter is part of the API (public, protected or both).
    pub(crate) fn has_api_setter(&self) -> bool {
        matches!(
            self.setter.as_deref(),
            Some("public" | "protected" | "protected internal")
        )
    }

    /// The parameter with the given name, when the member has one.
    pub(crate) fn param(&self, name: &str) -> Option<&Param> {
        self.params.iter().find(|param| param.name == name)
    }

    /// The names of the type parameters, in position order.
    pub(crate) fn type_param_names(&self) -> Vec<&str> {
        self.type_params
            .iter()
            .map(|param| param.name.as_str())
            .collect()
    }

    /// How far the member can be reached, when it has a visibility.
    pub(crate) fn reach(&self) -> Option<Reach> {
        self.visibility.map(Reach::new)
    }

    /// Whether the old callable is still on the new side as the same overload with optional
    /// parameters added at the end. Its qualified name changes with the parameter list, but every
    /// existing call still compiles, so the old overload is not removed.
    pub(crate) fn is_widened_in(&self, new: &Side) -> bool {
        let name = self.qualified.split('(').next();
        let count = self.params.len();
        new.members().any(|member| {
            member.qualified.split('(').next() == name
                && member.params.len() > count
                && member.params[..count]
                    .iter()
                    .zip(&self.params)
                    .all(|(a, b)| a.ty == b.ty && a.kind == b.kind)
                && member.params[count..].iter().all(|p| p.optional)
        })
    }

    /// A hit located at this member, with the placeholder values the rule adds.
    pub(crate) fn hit(&self, extra: Vec<(&'static str, String)>) -> Hit {
        Hit {
            symbol: self.qualified.clone(),
            kind: self.kind_word.clone(),
            file: self.file.clone(),
            line: self.line,
            extra,
        }
    }
}
