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

    /// Whether the protocol is limited to classes, by listing `AnyObject` among its parents.
    fn is_class_bound(&self) -> bool;

    /// The platforms the symbol is offered on, each with the version it starts at, or none for a
    /// platform it is unavailable on.
    fn platforms(&self) -> Vec<Platform>;

    /// The constraints of the extension that declares the member, one per requirement, as the page
    /// writes them without the closing full stop: `Element conforms to Equatable`.
    fn extension_constraints(&self) -> Vec<String>;

    /// Whether the symbol is an associated type of a protocol.
    fn is_associated_type(&self) -> bool;

    /// The types an associated type must conform to or inherit from, as written.
    fn associated_bounds(&self) -> Vec<String>;

    /// Whether a protocol extension gives the requirement a default implementation, so a type that
    /// conforms need not write it.
    fn has_default(&self) -> bool;

    /// Whether the member sits on a protocol's page without a requirement badge: a protocol
    /// extension added it, so conforming types need not implement it.
    fn is_extension_only(&self) -> bool;

    /// Whether the member is one the type only inherits from a protocol, which DocC synthesizes a
    /// page for.
    fn is_synthesized(&self) -> bool;
}

/// A platform a symbol is offered on and the version it starts at, or none when it is unavailable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Platform {
    /// The platform's name, such as `macOS`.
    pub(crate) name: String,
    /// The major, minor and patch version it starts at, or none for an unavailable platform.
    pub(crate) introduced: Option<(u64, u64, u64)>,
}

impl Platform {
    /// The platform and version as a page writes them: `macOS 14.0`, or `macOS unavailable`.
    pub(crate) fn describe(&self) -> String {
        match self.introduced {
            Some((major, minor, 0)) => format!("{} {major}.{minor}", self.name),
            Some((major, minor, patch)) => format!("{} {major}.{minor}.{patch}", self.name),
            None => format!("{} unavailable", self.name),
        }
    }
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

    fn is_class_bound(&self) -> bool {
        self.shape().attribute("ext.class_bound") == Some("true")
    }

    fn platforms(&self) -> Vec<Platform> {
        let raw = self.shape().attribute("ext.availability");
        let entries: Vec<serde_json::Value> = raw
            .and_then(|raw| serde_json::from_str(raw).ok())
            .unwrap_or_default();
        entries
            .iter()
            .filter_map(|entry| {
                let domain = entry.get("domain")?.as_str()?;
                if domain == "*" {
                    return None;
                }
                let number = |key: &str| {
                    let found = entry.pointer(&format!("/introduced/{key}"));
                    found.and_then(serde_json::Value::as_u64).unwrap_or(0)
                };
                let unavailable = entry
                    .get("isUnconditionallyUnavailable")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                Some(Platform {
                    name: domain.to_string(),
                    introduced: (!unavailable)
                        .then(|| (number("major"), number("minor"), number("patch"))),
                })
            })
            .collect()
    }

    fn extension_constraints(&self) -> Vec<String> {
        ext_text(self, "conformance_constraints")
            .map(|text| {
                let text = text.trim().trim_end_matches('.');
                text.split(" and ")
                    .map(|part| part.trim().to_string())
                    .collect()
            })
            .unwrap_or_default()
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

    fn is_extension_only(&self) -> bool {
        self.shape().attribute("ext.extension_only") == Some("true")
    }

    fn is_synthesized(&self) -> bool {
        self.shape().attribute("ext.synthesized") == Some("true")
    }
}
