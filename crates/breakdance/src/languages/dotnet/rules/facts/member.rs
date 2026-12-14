//! What the .NET rules ask of one symbol beyond what the shared core answers: whether it is API,
//! how far it reaches, whether it can be overridden, and what it obliges others to provide.

use super::reach::Reach;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{SymbolKind, Visibility};
use serde_json::Value;

/// The .NET facts of a symbol. Only API symbols take part in the rules: public or protected and
/// not hidden by `EditorBrowsable(Never)`, which the adapter records as the `internal` flag.
pub(crate) trait Member {
    /// Public or protected and not hidden: part of the API a consumer can call.
    fn is_api(&self) -> bool;

    /// Public and not hidden.
    fn is_public_api(&self) -> bool;

    /// Protected and not hidden.
    fn is_protected_api(&self) -> bool;

    /// How far the symbol can be reached, when it has a visibility.
    fn reach(&self) -> Option<Reach>;

    /// Whether the member is `virtual` or `abstract`, so that others may override it.
    fn is_overridable(&self) -> bool;

    /// Whether a property's setter is part of the API (public, protected or both). The adapter
    /// stores the setter's visibility in the `ext.setter` attribute as a JSON string, or null
    /// when the property has no setter.
    fn has_api_setter(&self) -> bool;

    /// Whether a property's getter is part of the API. The adapter stores the getter's visibility
    /// in the `ext.getter` attribute as a JSON string, or null when the property has no getter.
    fn has_api_getter(&self) -> bool;

    /// Whether the symbol can only be written: it has an API setter and no API getter.
    fn is_write_only(&self) -> bool {
        self.has_api_setter() && !self.has_api_getter()
    }

    /// Whether the new member is something a consumer calls and an implementer must provide:
    /// an API instance method, property, event or indexer.
    fn is_obligation(&self) -> bool;

    /// Whether `parent`, the member's type on the old side, now obliges others to provide the
    /// member: an API interface whose member has no default implementation, or any API type that
    /// gains an abstract member.
    fn is_obliged_by(&self, parent: &Symbol) -> bool;

    /// The new side's overload that this callable became when optional parameters were added at
    /// the end, if there is one. Its qualified name changes with the parameter list, but every
    /// existing call still compiles, so the old overload is not removed.
    fn widened_in<'a>(&self, new: &'a Side) -> Option<&'a Symbol>;

    /// Whether the old callable is still on the new side as a widened overload (see
    /// [`Member::widened_in`]).
    fn is_widened_in(&self, new: &Side) -> bool {
        self.widened_in(new).is_some()
    }
}

impl Member for Symbol {
    fn is_api(&self) -> bool {
        self.is_public_api() || self.is_protected_api()
    }

    fn is_public_api(&self) -> bool {
        self.visibility() == Some(Visibility::Public) && !self.is_internal()
    }

    fn is_protected_api(&self) -> bool {
        self.visibility() == Some(Visibility::Protected) && !self.is_internal()
    }

    fn reach(&self) -> Option<Reach> {
        self.visibility().map(Reach::new)
    }

    fn is_overridable(&self) -> bool {
        self.has_modifier("virtual") || self.has_modifier("abstract")
    }

    fn has_api_setter(&self) -> bool {
        let setter = self
            .shape()
            .attribute("ext.setter")
            .and_then(|value| serde_json::from_str::<Value>(value).ok());
        matches!(
            setter.as_ref().and_then(Value::as_str),
            Some("public" | "protected" | "protected internal")
        )
    }

    fn has_api_getter(&self) -> bool {
        let getter = self
            .shape()
            .attribute("ext.getter")
            .and_then(|value| serde_json::from_str::<Value>(value).ok());
        matches!(
            getter.as_ref().and_then(Value::as_str),
            Some("public" | "protected" | "protected internal")
        )
    }

    fn is_obligation(&self) -> bool {
        let callable = [
            SymbolKind::Method,
            SymbolKind::Property,
            SymbolKind::Event,
            SymbolKind::Subscript,
        ];
        self.is_api()
            && callable.into_iter().any(|kind| self.is_kind(kind))
            && !self.has_modifier("static")
    }

    fn is_obliged_by(&self, parent: &Symbol) -> bool {
        let interface = parent.is_kind(SymbolKind::Interface) && !self.has_modifier("default");
        parent.is_api() && (interface || self.has_modifier("abstract"))
    }

    fn widened_in<'a>(&self, new: &'a Side) -> Option<&'a Symbol> {
        let (name, count) = (self.qualified().split('(').next(), self.params().len());
        new.symbols().iter().find(|member| {
            let params = member.params();
            member.qualified().split('(').next() == name
                && params.len() > count
                && params[..count]
                    .iter()
                    .zip(self.params())
                    .all(|(a, b)| !a.type_differs_from(b) && a.kind() == b.kind())
                && params[count..].iter().all(Param::is_optional)
        })
    }
}
