//! One symbol of a snapshot with the facts the Rust rules compare.

use std::collections::{BTreeSet, HashMap};

use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;

use super::{Hit, Parameter, SideRows, WrittenType};

/// One symbol of a snapshot. Its facts are read once, when the snapshot is loaded.
pub struct Symbol {
    qualified: String,
    name: String,
    kind: String,
    parent: Option<String>,
    value: Option<String>,
    deprecated: bool,
    file: Option<String>,
    line: Option<i64>,
    modifiers: BTreeSet<String>,
    attributes: HashMap<String, String>,
    relations: Vec<(String, String)>,
    public: bool,
    internal: bool,
    written_type: Option<String>,
    parameters: Vec<Parameter>,
    returns: Option<String>,
}

impl Symbol {
    /// Reads one symbol row with its written type, parameters and return type.
    pub fn load(
        conn: &Connection,
        row: &SymbolRow,
        public: bool,
        rows: &SideRows,
    ) -> Result<Symbol> {
        let callable = matches!(row.source_kind.as_str(), "function" | "method");
        let written_type = match row.type_id {
            Some(ty) => Some(schema::type_row(conn, ty)?.text),
            None => None,
        };
        let parameters = if callable {
            schema::params_of(conn, row.id)?
                .into_iter()
                .map(|p| -> Result<Parameter> {
                    let ty = match p.type_id {
                        Some(ty) => Some(schema::type_row(conn, ty)?.text),
                        None => None,
                    };
                    Ok(Parameter::new(p.name, ty))
                })
                .collect::<Result<Vec<Parameter>>>()?
        } else {
            Vec::new()
        };
        let returns = if callable {
            match schema::signature_of(conn, row.id)?.and_then(|s| s.returns_type_id) {
                Some(ty) => Some(schema::type_row(conn, ty)?.text),
                None => None,
            }
        } else {
            None
        };
        Ok(Symbol {
            qualified: row.qualified_name.clone(),
            name: row.name.clone(),
            kind: row.source_kind.clone(),
            parent: row.parent_name.clone().filter(|p| !p.is_empty()),
            value: row.value.clone().filter(|v| !v.is_empty()),
            deprecated: row.deprecated,
            file: row.file.clone(),
            line: row.line,
            modifiers: rows.modifiers_of(row.id).into_iter().collect(),
            attributes: rows.attributes_of(row.id).into_iter().collect(),
            relations: rows.relations_of(row.id),
            public,
            internal: row.visibility == Some(Visibility::Internal),
            written_type,
            parameters,
            returns,
        })
    }

    /// The qualified name, such as `crate::shapes::Point`.
    pub fn qualified(&self) -> &str {
        &self.qualified
    }

    /// The unqualified name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The source kind, such as `struct`, `enum_case` or `method`.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The qualified name of the enclosing symbol, when there is one.
    pub fn parent(&self) -> Option<&str> {
        self.parent.as_deref()
    }

    /// The constant or default value as written, when there is one.
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// The file the symbol is declared in, when the snapshot records one.
    pub fn file(&self) -> Option<&str> {
        self.file.as_deref()
    }

    /// The line the symbol is declared on, when the snapshot records one.
    pub fn line(&self) -> Option<i64> {
        self.line
    }

    /// Whether the symbol is marked deprecated.
    pub fn is_deprecated(&self) -> bool {
        self.deprecated
    }

    /// Whether the symbol and every enclosing symbol is public.
    pub fn is_public(&self) -> bool {
        self.public
    }

    /// Whether the symbol is visible to its own crate only.
    pub fn is_internal(&self) -> bool {
        self.internal
    }

    /// Whether the symbol is a function or a method.
    pub fn is_callable(&self) -> bool {
        matches!(self.kind.as_str(), "function" | "method")
    }

    /// Whether the symbol carries this modifier word, such as `unsafe` or `default`.
    pub fn has(&self, modifier: &str) -> bool {
        self.modifiers.contains(modifier)
    }

    /// The modifier words of the symbol, sorted.
    pub fn modifiers(&self) -> &BTreeSet<String> {
        &self.modifiers
    }

    /// Whether the symbol is marked `#[non_exhaustive]`.
    pub fn is_non_exhaustive(&self) -> bool {
        self.has("non_exhaustive")
    }

    /// Whether the snapshot omitted some of the symbol's fields.
    pub fn has_stripped_fields(&self) -> bool {
        self.has_attribute("ext.has_stripped_fields", "true")
    }

    /// Whether the snapshot omitted some of the symbol's variants.
    pub fn has_stripped_variants(&self) -> bool {
        self.has_attribute("ext.has_stripped_variants", "true")
    }

    /// Whether the symbol has this attribute with this value.
    pub fn has_attribute(&self, key: &str, value: &str) -> bool {
        self.attributes.get(key).is_some_and(|found| found == value)
    }

    /// Every type the symbol relates to through this relation word, in snapshot order.
    pub fn related(&self, relation: &str) -> Vec<WrittenType<'_>> {
        self.relations
            .iter()
            .filter(|(word, _)| word.as_str() == relation)
            .map(|(_, text)| WrittenType::new(text.as_str()))
            .collect()
    }

    /// The type the symbol was written with, for fields, constants and statics.
    pub fn written_type(&self) -> Option<&str> {
        self.written_type.as_deref()
    }

    /// The parameters of a function or method, in position order.
    pub fn parameters(&self) -> &[Parameter] {
        &self.parameters
    }

    /// The return type as written, for a function or method that declares one.
    pub fn returns(&self) -> Option<&str> {
        self.returns.as_deref()
    }

    /// A hit at this symbol, naming it, with the given detail.
    pub fn hit(&self, detail: impl Into<String>) -> Hit {
        Hit::at(self, &self.qualified, detail)
    }

    /// A hit at this symbol whose detail is its own name.
    pub fn named_hit(&self) -> Hit {
        self.hit(self.name.as_str())
    }
}
