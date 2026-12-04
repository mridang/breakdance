//! One loaded symbol of a snapshot with the facts the TypeScript rules read about it.

use super::group::Group;
use super::hit::Hit;
use super::param::ParamFact;
use super::type_text::TypeText;
use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::{Modifier, Visibility};
use anyhow::Result;
use rusqlite::Connection;

/// One symbol of a snapshot with the facts the rules read about it.
pub(crate) struct Member {
    pub(crate) row: SymbolRow,
    /// `parent.name`, or `.name` for a root member.
    pub(crate) path: String,
    pub(crate) group: Option<Group>,
    pub(crate) readonly: bool,
    pub(crate) is_static: bool,
    pub(crate) is_abstract: bool,
    /// Declared type text of a property or field.
    pub(crate) ty: Option<TypeText>,
    /// The `optional` keyword. The normalised modifier vocabulary has no word for it, so the raw
    /// keyword is what identifies it.
    pub(crate) optional: bool,
    pub(crate) params: Vec<ParamFact>,
    pub(crate) returns: Option<TypeText>,
    pub(crate) bases: Vec<String>,
}

impl Member {
    /// Reads the facts of one row from the stored tables.
    pub(crate) fn load(conn: &Connection, row: SymbolRow) -> Result<Member> {
        let modifiers = schema::modifiers_of(conn, row.id)?;
        let has = |word: Modifier| modifiers.iter().any(|m| m.modifier == Some(word));
        let params = schema::params_of(conn, row.id)?
            .into_iter()
            .map(|p| ParamFact::load(conn, p))
            .collect::<Result<Vec<ParamFact>>>()?;
        let returns = match schema::signature_of(conn, row.id)? {
            Some(sig) => TypeText::load(conn, sig.returns_type_id)?,
            None => None,
        };
        let bases = schema::relations_of(conn, row.id)?
            .into_iter()
            .map(|r| Member::base_name(conn, r.type_id))
            .collect::<Result<Vec<String>>>()?;
        Ok(Member {
            path: format!("{}.{}", row.parent_name.as_deref().unwrap_or(""), row.name),
            group: Group::of(&row),
            readonly: has(Modifier::Readonly),
            is_static: has(Modifier::Static),
            is_abstract: has(Modifier::Abstract),
            ty: TypeText::load(conn, row.type_id)?,
            optional: modifiers.iter().any(|m| m.source_keyword == "optional"),
            params,
            returns,
            bases,
            row,
        })
    }

    /// The canonical name of a base: the target's name when the reference resolved, else its text.
    fn base_name(conn: &Connection, type_id: i64) -> Result<String> {
        let row = schema::type_row(conn, type_id)?;
        Ok(row.target_name.unwrap_or(row.text))
    }

    /// The kind word a message shows: the normalised kind, else the raw word.
    pub(crate) fn kind_word(&self) -> String {
        self.row
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| self.row.source_kind.clone())
    }

    /// True for a public symbol.
    pub(crate) fn is_public(&self) -> bool {
        self.row.visibility == Some(Visibility::Public)
    }

    /// The name of the container, or the empty string for a root member.
    pub(crate) fn parent_name(&self) -> &str {
        self.row.parent_name.as_deref().unwrap_or("")
    }

    /// True when a parameter sits at this position.
    pub(crate) fn has_param_at(&self, position: i64) -> bool {
        self.params.iter().any(|q| q.position == position)
    }

    /// A hit that points at this member, with the given detail text.
    pub(crate) fn hit(&self, detail: impl Into<String>) -> Hit {
        Hit {
            kind: self.kind_word(),
            symbol: self.display_path(),
            detail: detail.into(),
            file: self.row.file.clone(),
            line: self.row.line,
        }
    }

    /// The path as a reader sees it: `greet`, `Store.get`.
    fn display_path(&self) -> String {
        self.path
            .strip_prefix('.')
            .unwrap_or(&self.path)
            .to_string()
    }
}
