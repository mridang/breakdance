//! One public symbol with the facts the Swift rules compare, and the questions they ask of it.

use crate::ir::rule::{Finding, Rule, render};
use crate::ir::vocab::SymbolKind;
use std::collections::{BTreeMap, BTreeSet};

/// One public symbol with the facts the Swift rules compare.
///
/// A symbol is identified across the two snapshots by its qualified name. Its modifiers are the
/// keywords as the author wrote them, so `open` and `final` are read from the source text.
#[derive(Debug, Clone)]
pub struct Public {
    /// The qualified name, which identifies the symbol across the two snapshots.
    pub qualified_name: String,
    /// The IR kind word, or the source kind when the kind is outside the vocabulary.
    pub kind: String,
    /// The qualified name of the enclosing symbol, when there is one.
    pub parent: Option<String>,
    /// The source file the symbol is declared in.
    pub file: Option<String>,
    /// The line the symbol is declared on.
    pub line: Option<i64>,
    /// Written type of a symbol with no signature (a property, alias or constant). `None` when the
    /// symbol has a signature or neither a type nor a value.
    pub attr: Option<String>,
    /// Return type as written, when the signature names one.
    pub returns: Option<String>,
    /// The parameters of the signature, in position order.
    pub params: Vec<PublicParam>,
    /// Type text of each supertype (conformance, extension, ...).
    pub supertypes: Vec<String>,
    /// Modifier keywords as written: `final`, `static`, `class`, `let`, `open`, ...
    pub modifiers: BTreeSet<String>,
    /// Raw value of an enum case, as source text.
    pub value: Option<String>,
    /// Each type parameter by name, with the text of every bound it has.
    pub type_params: BTreeMap<String, BTreeSet<String>>,
}

impl Public {
    /// Whether the symbol carries the modifier keyword, as written in the source.
    pub fn has_modifier(&self, word: &str) -> bool {
        self.modifiers.contains(word)
    }

    /// Whether the symbol is `open`, so that clients outside the module could subclass or override
    /// it.
    pub fn is_open(&self) -> bool {
        self.has_modifier("open")
    }

    /// Whether the symbol is a static member: `static`, or `class` for a type member.
    pub fn is_static(&self) -> bool {
        self.has_modifier("static") || self.has_modifier("class")
    }

    /// Whether the symbol has the given IR kind.
    pub fn is_kind(&self, kind: SymbolKind) -> bool {
        self.kind == kind.as_str()
    }

    /// Whether the symbol is a method or a property, the members a subclass can override or call.
    pub fn is_method_or_property(&self) -> bool {
        self.is_kind(SymbolKind::Method) || self.is_kind(SymbolKind::Property)
    }

    /// Whether the symbol is a function, a method or a constructor.
    pub fn is_callable(&self) -> bool {
        [
            SymbolKind::Function,
            SymbolKind::Method,
            SymbolKind::Constructor,
        ]
        .into_iter()
        .any(|kind| self.is_kind(kind))
    }

    /// Whether the callable takes a parameter at this position.
    pub fn has_param_at(&self, position: i64) -> bool {
        self.params.iter().any(|p| p.position == position)
    }

    /// A finding about this symbol, with the rule's message filled in from `vars`.
    pub fn finding(&self, rule: &dyn Rule, vars: &[(&str, &str)]) -> Finding {
        Finding {
            rule: rule.id(),
            severity: rule.severity(),
            symbol: self.qualified_name.clone(),
            file: self.file.clone(),
            line: self.line,
            message: render(rule.message(), vars),
        }
    }
}

/// One parameter of a public callable, as the rules compare it.
#[derive(Debug, Clone)]
pub struct PublicParam {
    /// The zero-based position of the parameter in the signature.
    pub position: i64,
    /// The internal name of the parameter.
    pub name: String,
    /// The written type text, empty when the type is unknown.
    pub ty: String,
    /// Whether the parameter has a default, so callers may omit it.
    pub optional: bool,
    /// The parameter kind word the IR stores: `keyword_only`, `by_ref`, `variadic`, ...
    pub source_kind: String,
    /// The default expression, when the parameter has one.
    pub default: Option<String>,
}

impl PublicParam {
    /// Whether the parameter is passed by reference (`inout`) or out.
    pub fn is_by_reference(&self) -> bool {
        matches!(self.source_kind.as_str(), "by_ref" | "out")
    }

    /// Whether the parameter is variadic, so it takes any number of arguments.
    pub fn is_variadic(&self) -> bool {
        self.source_kind == "variadic"
    }
}
