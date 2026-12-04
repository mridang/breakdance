//! One symbol of a snapshot, read through the questions the Ruby rules ask of it.

use super::parameters::Parameters;
use super::symbols::Symbols;
use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;

/// Longest superclass chain followed when looking for an inherited method.
const MAX_ANCESTORS: usize = 64;

/// A symbol of one snapshot, viewed as a Ruby member, class or module.
#[derive(Clone, Copy)]
pub(crate) struct Member<'a> {
    row: &'a SymbolRow,
}

impl<'a> Member<'a> {
    /// Wraps a symbol row.
    pub(crate) fn new(row: &'a SymbolRow) -> Self {
        Self { row }
    }

    /// The row this symbol was read from.
    pub(crate) fn row(&self) -> &'a SymbolRow {
        self.row
    }

    /// The row id of the symbol in the store.
    pub(crate) fn id(&self) -> i64 {
        self.row.id
    }

    /// The kind of the symbol, when the store recorded one.
    pub(crate) fn kind(&self) -> Option<SymbolKind> {
        self.row.kind
    }

    /// The visibility of the symbol, when the store recorded one.
    pub(crate) fn visibility(&self) -> Option<Visibility> {
        self.row.visibility
    }

    /// The assigned value text of a constant, when there is one.
    pub(crate) fn value(&self) -> Option<&str> {
        self.row.value.as_deref()
    }

    /// The row id of the declared type, when there is one.
    pub(crate) fn type_id(&self) -> Option<i64> {
        self.row.type_id
    }

    /// The name of the class or module that holds this symbol.
    pub(crate) fn parent_name(&self) -> Option<&str> {
        self.row.parent_name.as_deref()
    }

    /// True for a public symbol.
    pub(crate) fn is_public(&self) -> bool {
        self.visibility() == Some(Visibility::Public)
    }

    /// True for a private symbol.
    pub(crate) fn is_private(&self) -> bool {
        self.visibility() == Some(Visibility::Private)
    }

    /// True for a method or constructor, the symbols that take parameters.
    pub(crate) fn is_callable(&self) -> bool {
        matches!(
            self.kind(),
            Some(SymbolKind::Method | SymbolKind::Constructor)
        )
    }

    /// True for a method or a property, the members a class can lose or move.
    pub(crate) fn is_method_or_property(&self) -> bool {
        matches!(self.kind(), Some(SymbolKind::Method | SymbolKind::Property))
    }

    /// True for a property.
    pub(crate) fn is_property(&self) -> bool {
        self.kind() == Some(SymbolKind::Property)
    }

    /// True for a class or a module, the kinds that hold members.
    pub(crate) fn is_namespace(&self) -> bool {
        matches!(self.kind(), Some(SymbolKind::Class | SymbolKind::Mixin))
    }

    /// Access level as a rank in order of width: public, protected, private. Internal has no
    /// place in the order, so it has no rank.
    pub(crate) fn visibility_rank(&self) -> Option<u8> {
        match self.visibility()? {
            Visibility::Public => Some(2),
            Visibility::Protected => Some(1),
            Visibility::Private => Some(0),
            Visibility::Internal => None,
        }
    }

    /// The separator between the class and the member in the qualified name: `#` for an instance
    /// member and `.` for a singleton one.
    pub(crate) fn separator(&self) -> Option<&str> {
        let parent = self.parent_name()?;
        let rest = self.row.qualified_name.strip_prefix(parent)?;
        rest.strip_suffix(self.row.name.as_str())
    }

    /// The parameters of this callable, read from the store.
    pub(crate) fn parameters(&self, conn: &Connection) -> Result<Parameters> {
        Parameters::load(conn, self.id())
    }

    /// The written return type of this method, when its signature declares one.
    pub(crate) fn return_text(&self, conn: &Connection) -> Result<Option<String>> {
        match schema::signature_of(conn, self.id())?.and_then(|s| s.returns_type_id) {
            Some(ty) => Ok(Some(schema::type_row(conn, ty)?.text)),
            None => Ok(None),
        }
    }

    /// The declared type text of this symbol, when it has a type.
    pub(crate) fn type_text(&self, conn: &Connection) -> Result<Option<String>> {
        match self.type_id() {
            Some(ty) => Ok(Some(schema::type_row(conn, ty)?.text)),
            None => Ok(None),
        }
    }

    /// True when the symbol carries the readonly modifier.
    pub(crate) fn is_readonly(&self, conn: &Connection) -> Result<bool> {
        Ok(schema::modifiers_of(conn, self.id())?
            .iter()
            .any(|m| m.modifier == Some(Modifier::Readonly)))
    }

    /// The superclass recorded on this class, as its quoted name. `Object` and an empty value
    /// mean none.
    pub(crate) fn superclass(&self, conn: &Connection) -> Result<Option<String>> {
        let found = schema::attributes_of(conn, self.id())?
            .into_iter()
            .find(|a| a.key == "ext.superclass")
            .map(|a| a.value);
        Ok(found
            .and_then(|text| serde_json::from_str::<String>(&text).ok())
            .filter(|name| !name.is_empty() && name != "Object"))
    }

    /// True when the member is still reachable in the new snapshot, through an ancestor of its
    /// class or as the twin in the other scope, so removing it from its class is not a removal.
    pub(crate) fn is_moved(&self, conn: &Connection, new: &Symbols) -> Result<bool> {
        Ok(self.reachable_through_ancestor(conn, new)? || self.scope_twin(new).is_some())
    }

    /// True when the new snapshot still defines the member on an ancestor of its class, so the
    /// method stays callable through the subclass.
    pub(crate) fn reachable_through_ancestor(
        &self,
        conn: &Connection,
        new: &Symbols,
    ) -> Result<bool> {
        if !self.is_method_or_property() {
            return Ok(false);
        }
        match self.parent_name() {
            Some(parent) => self.provided_by(conn, new, parent, 0),
            None => Ok(false),
        }
    }

    /// Walks up from `class`, looking for an ancestor that still defines this member name.
    fn provided_by(
        &self,
        conn: &Connection,
        new: &Symbols,
        class: &str,
        depth: usize,
    ) -> Result<bool> {
        let Some(sep) = self.separator() else {
            return Ok(false);
        };
        if depth == MAX_ANCESTORS {
            return Ok(false);
        }
        let Some(class_row) = new.get(class) else {
            return Ok(false);
        };
        let Some(sup) = class_row.superclass(conn)? else {
            return Ok(false);
        };
        let candidate = format!("{sup}{sep}{}", self.row.name);
        let found = new.get(&candidate).is_some_and(|f| !f.is_private());
        if found {
            return Ok(true);
        }
        self.provided_by(conn, new, &sup, depth + 1)
    }

    /// The member of the other scope with the same name: `A#m` for `A.m` and `A.m` for `A#m`. Ruby
    /// names a singleton method and an instance method of one name with different separators, so a
    /// method that moved between the two has no symbol under its old name in the new snapshot.
    pub(crate) fn scope_twin<'b>(&self, new: &'b Symbols) -> Option<Member<'b>> {
        if !self.is_method_or_property() || new.contains(&self.row.qualified_name) {
            return None;
        }
        let parent = self.parent_name()?;
        let other = match self.separator()? {
            "#" => ".",
            "." => "#",
            _ => return None,
        };
        new.get(&format!("{parent}{other}{}", self.row.name))
    }
}
