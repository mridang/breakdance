//! What the Swift rules ask of one symbol beyond what the shared core answers.

use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;

/// The Swift facts of a symbol. Its modifiers are the keywords as the author wrote them, so
/// `open` and `final` are read from the source text.
pub(crate) trait Member {
    /// Whether the symbol is `open`, so that clients outside the module could subclass or
    /// override it.
    fn is_open(&self) -> bool;

    /// Whether the symbol is a static member: `static`, or `class` for a type member.
    fn is_static(&self) -> bool;

    /// Whether the symbol is a method or a property, the members a subclass can override or call.
    fn is_method_or_property(&self) -> bool;

    /// Whether the symbol is a function, a method or a constructor.
    fn is_callable(&self) -> bool;

    /// The written type of a symbol with no signature (a property, alias or constant): its type,
    /// or an empty one when it records only a value. Nothing when the symbol has a signature or
    /// neither a type nor a value.
    fn declared_type(&self) -> Option<&str>;

    /// The call-site label of each parameter in position order, `_` for none, when the snapshot
    /// records them for a callable.
    fn labels(&self) -> Option<Vec<String>>;

    /// Whether the callable is marked `@discardableResult`, so callers may drop its result.
    fn is_discardable(&self) -> bool;

    /// The type the callable declares it throws: `any Error` for a plain `throws`, the written
    /// type for typed throws. Nothing for a callable that does not throw, or only rethrows.
    fn thrown(&self) -> Option<String>;

    /// The `?` or `!` that makes an initializer failable.
    fn failable(&self) -> Option<String>;

    /// Whether the property or variable has a getter and no setter, so it cannot be assigned.
    fn is_get_only(&self) -> bool;

    /// Whether the symbol is an associated type of a protocol.
    fn is_associated_type(&self) -> bool;

    /// The types an associated type must conform to or inherit from, as written.
    fn associated_bounds(&self) -> Vec<String>;

    /// Whether a protocol extension gives the requirement a default implementation, so a type that
    /// conforms need not write it.
    fn has_default(&self) -> bool;

    /// Whether the member is one the type only inherits from a protocol, which DocC synthesizes a
    /// page for.
    fn is_synthesized(&self) -> bool;
}

/// The text the adapter recorded under an `ext` key.
fn ext_text(symbol: &Symbol, key: &str) -> Option<String> {
    let raw = symbol.shape().attribute(&format!("ext.{key}"))?;
    serde_json::from_str(raw).ok()
}

impl Member for Symbol {
    fn is_open(&self) -> bool {
        self.has_modifier("open")
    }

    fn is_static(&self) -> bool {
        self.has_modifier("static") || self.has_modifier("class")
    }

    fn is_method_or_property(&self) -> bool {
        self.is_kind(SymbolKind::Method) || self.is_kind(SymbolKind::Property)
    }

    fn is_callable(&self) -> bool {
        [
            SymbolKind::Function,
            SymbolKind::Method,
            SymbolKind::Constructor,
        ]
        .into_iter()
        .any(|kind| self.is_kind(kind))
    }

    fn declared_type(&self) -> Option<&str> {
        match (self.has_signature(), self.type_text(), self.value_text()) {
            (true, _, _) | (false, None, None) => None,
            (false, Some(written), _) => Some(written),
            (false, None, Some(_)) => Some(""),
        }
    }

    fn labels(&self) -> Option<Vec<String>> {
        serde_json::from_str(self.shape().attribute("ext.param_labels")?).ok()
    }

    fn is_discardable(&self) -> bool {
        self.shape().attribute("ext.discardable_result") == Some("true")
    }

    fn thrown(&self) -> Option<String> {
        ext_text(self, "throws")
    }

    fn failable(&self) -> Option<String> {
        ext_text(self, "failable")
    }

    fn is_get_only(&self) -> bool {
        self.shape().attribute("ext.get_only") == Some("true")
    }

    fn is_associated_type(&self) -> bool {
        ext_text(self, "swift_kind").as_deref() == Some("swift.associatedtype")
    }

    fn associated_bounds(&self) -> Vec<String> {
        let raw = self.shape().attribute("ext.bounds");
        raw.and_then(|raw| serde_json::from_str(raw).ok())
            .unwrap_or_default()
    }

    fn has_default(&self) -> bool {
        self.shape().attribute("ext.has_default") == Some("true")
    }

    fn is_synthesized(&self) -> bool {
        self.shape().attribute("ext.synthesized") == Some("true")
    }
}
