//! One symbol of a snapshot, with the facts the comparison rules read from it.

use super::param::Param;
use super::shape::Shape;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::vocab::{SymbolKind, Visibility};

/// A symbol as one snapshot records it: its name, kind, visibility, value, type, signature,
/// parameters and shape.
pub(crate) struct Symbol {
    qualified: String,
    name: String,
    kind: Option<String>,
    source_kind: String,
    visibility: Option<String>,
    internal: bool,
    deprecated: bool,
    parent: Option<String>,
    value: Option<String>,
    type_text: Option<String>,
    has_signature: bool,
    returns: Option<String>,
    is_alias: bool,
    params: Vec<Param>,
    file: Option<String>,
    line: Option<i64>,
    shape: Shape,
    public_api: bool,
}

impl Symbol {
    /// Builds a symbol from its row, its signature (when it has one), its alias flag and its
    /// parameters. The value is kept as written; `value` reads an empty one as no value.
    pub(crate) fn new(
        row: SymbolRow,
        signature: Option<Option<String>>,
        is_alias: bool,
        params: Vec<Param>,
    ) -> Self {
        Self {
            has_signature: signature.is_some(),
            returns: signature.flatten(),
            qualified: row.qualified,
            name: row.name,
            kind: row.kind,
            source_kind: row.source_kind,
            visibility: row.visibility,
            internal: row.internal,
            deprecated: row.deprecated,
            parent: row.parent_name,
            value: row.value,
            type_text: row.type_text,
            is_alias,
            params,
            file: row.file,
            line: row.line,
            shape: Shape::default(),
            public_api: false,
        }
    }

    /// The same symbol with the modifiers, supertypes, type parameters and attributes it declares.
    pub(crate) fn with_shape(self, shape: Shape) -> Self {
        Self { shape, ..self }
    }

    /// The same symbol, marked as public API or not on its own row: it is public and so is every
    /// enclosing symbol its row links to. Two symbols that share a qualified name can differ.
    pub(crate) fn with_public_api(self, public_api: bool) -> Self {
        Self { public_api, ..self }
    }

    /// Whether this very symbol is public API, as `with_public_api` marked it. A symbol that was
    /// never marked is not.
    pub(crate) fn in_public_api(&self) -> bool {
        self.public_api
    }

    /// The fully qualified name of the symbol.
    pub(crate) fn qualified(&self) -> &str {
        &self.qualified
    }

    /// The unqualified name of the symbol.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The kind shown in findings: the recorded kind, or the source kind when none is recorded.
    pub(crate) fn display_kind(&self) -> String {
        self.kind
            .clone()
            .unwrap_or_else(|| self.source_kind.clone())
    }

    /// The file and line where the symbol is declared.
    pub(crate) fn location(&self) -> (Option<String>, Option<i64>) {
        (self.file.clone(), self.line)
    }

    /// The source kind the extractor recorded for the symbol, such as `function` or `struct`.
    pub(crate) fn source_kind(&self) -> &str {
        &self.source_kind
    }

    /// The kind the extractor mapped the symbol to, when it mapped it to a known one.
    pub(crate) fn kind(&self) -> Option<SymbolKind> {
        self.kind.as_deref()?.parse().ok()
    }

    /// Whether the extractor mapped the symbol to this kind.
    pub(crate) fn is_kind(&self, kind: SymbolKind) -> bool {
        self.kind.as_deref() == Some(kind.as_str())
    }

    /// The visibility of the symbol, when the snapshot records a known one.
    pub(crate) fn visibility(&self) -> Option<Visibility> {
        self.visibility.as_deref()?.parse().ok()
    }

    /// The visibility as the snapshot records it, known or not.
    pub(crate) fn visibility_text(&self) -> Option<&str> {
        self.visibility.as_deref()
    }

    /// Whether the symbol is hidden from consumers even though its visibility shows it.
    pub(crate) fn is_internal(&self) -> bool {
        self.internal
    }

    /// Whether the symbol is marked deprecated.
    pub(crate) fn is_deprecated(&self) -> bool {
        self.deprecated
    }

    /// The qualified name of the enclosing symbol, when there is one.
    pub(crate) fn parent(&self) -> Option<&str> {
        self.parent.as_deref()
    }

    /// The modifiers, supertypes, type parameters and attributes the symbol declares.
    pub(crate) fn shape(&self) -> &Shape {
        &self.shape
    }

    /// Whether the symbol carries the modifier keyword as the language wrote it.
    pub(crate) fn has_modifier(&self, word: &str) -> bool {
        self.shape.has_modifier(word)
    }

    /// Whether the symbol is an interface.
    pub(crate) fn is_interface(&self) -> bool {
        self.source_kind == "interface"
    }

    /// Whether the symbol defines a type: a struct or a type alias.
    pub(crate) fn is_type_definition(&self) -> bool {
        matches!(self.source_kind.as_str(), "type_alias" | "struct")
    }

    /// Whether the symbol is a constant.
    pub(crate) fn is_constant(&self) -> bool {
        self.source_kind == "constant"
    }

    /// Whether the symbol is a function or a method, the two kinds that take parameters.
    pub(crate) fn is_function_or_method(&self) -> bool {
        matches!(self.source_kind.as_str(), "function" | "method")
    }

    /// Whether the snapshot records a signature for the symbol.
    pub(crate) fn has_signature(&self) -> bool {
        self.has_signature
    }

    /// Whether the symbol is declared as a type alias.
    pub(crate) fn is_alias(&self) -> bool {
        self.is_alias
    }

    /// The declared type of the symbol, when one is recorded.
    pub(crate) fn type_text(&self) -> Option<&str> {
        self.type_text.as_deref()
    }

    /// The declared type of the symbol, or an empty string when none is recorded.
    pub(crate) fn written_type(&self) -> &str {
        self.type_text.as_deref().unwrap_or("")
    }

    /// The constant value of the symbol, when a non-empty one is recorded.
    pub(crate) fn value(&self) -> Option<&str> {
        self.value.as_deref().filter(|v| !v.is_empty())
    }

    /// The value text exactly as the snapshot records it, an empty value included.
    pub(crate) fn value_text(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// The return type of the symbol's signature, when one is recorded.
    pub(crate) fn returns(&self) -> Option<&str> {
        self.returns.as_deref()
    }

    /// The parameters of the symbol, in position order.
    pub(crate) fn params(&self) -> &[Param] {
        &self.params
    }

    /// The parameter with the given name, when there is one.
    pub(crate) fn param_named(&self, name: &str) -> Option<&Param> {
        self.params.iter().find(|p| p.name() == name)
    }

    /// The parameter at the given position, when there is one.
    pub(crate) fn parameter_at(&self, position: i64) -> Option<&Param> {
        self.params.iter().find(|p| p.position() == position)
    }

    /// Describes the parameters from the given index to the end, comma separated.
    pub(crate) fn describe_params_from(&self, index: usize) -> String {
        self.params[index..]
            .iter()
            .map(Param::describe)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(test)]
#[path = "symbol.test.rs"]
mod tests;
