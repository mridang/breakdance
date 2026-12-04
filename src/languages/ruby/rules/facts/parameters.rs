//! The parameters of one callable, and how they compare with the parameters of the same callable
//! in the other snapshot.

use super::change::Change;
use crate::ir::schema::{self, ParamRow};
use crate::ir::vocab::ParamKind;
use anyhow::Result;
use rusqlite::Connection;

/// The parameters of one callable, in declaration order.
pub(crate) struct Parameters(Vec<ParamRow>);

impl Parameters {
    /// Loads the parameters of the callable with this row id.
    pub(crate) fn load(conn: &Connection, symbol_id: i64) -> Result<Self> {
        Ok(Self(schema::params_of(conn, symbol_id)?))
    }

    /// The positional parameters, required and optional.
    pub(crate) fn positional(&self) -> Vec<&ParamRow> {
        self.0
            .iter()
            .filter(|p| {
                matches!(
                    p.param_kind,
                    Some(ParamKind::PositionalOnly | ParamKind::PositionalOrKeyword)
                )
            })
            .collect()
    }

    /// The keyword-only parameters.
    pub(crate) fn keywords(&self) -> Vec<&ParamRow> {
        self.0
            .iter()
            .filter(|p| p.param_kind == Some(ParamKind::KeywordOnly))
            .collect()
    }

    /// True when the callable has a parameter of the given kind.
    pub(crate) fn has(&self, kind: ParamKind) -> bool {
        self.0.iter().any(|p| p.param_kind == Some(kind))
    }

    /// The parameter with this name, when there is one.
    pub(crate) fn named(&self, name: &str) -> Option<&ParamRow> {
        self.0.iter().find(|p| p.name == name)
    }

    /// Each parameter of this side paired with the parameter of the same name in `after`.
    pub(crate) fn paired_by_name<'a>(&'a self, after: &'a Parameters) -> Vec<Change<&'a ParamRow>> {
        self.0
            .iter()
            .filter_map(|p| after.named(&p.name).map(|q| Change::pair(p, q)))
            .collect()
    }

    /// Names of parameters a caller can no longer pass when going from this side to `after`, or
    /// whose catch-all went away.
    pub(crate) fn removed_by(&self, after: &Parameters) -> Vec<String> {
        let (old_pos, new_pos) = (self.positional(), after.positional());
        let positional: Vec<String> =
            if new_pos.len() < old_pos.len() && !after.has(ParamKind::VarPositional) {
                old_pos[new_pos.len()..]
                    .iter()
                    .map(|p| p.name.clone())
                    .collect()
            } else {
                Vec::new()
            };
        let new_keywords = after.keywords();
        let keywords: Vec<String> = if after.has(ParamKind::VarKeyword) {
            Vec::new()
        } else {
            self.keywords()
                .into_iter()
                .filter(|kw| !new_keywords.iter().any(|n| n.name == kw.name))
                .map(|kw| kw.name.clone())
                .collect()
        };
        let catch_alls: Vec<String> = [ParamKind::VarPositional, ParamKind::VarKeyword]
            .into_iter()
            .filter(|kind| self.has(*kind) && !after.has(*kind))
            .flat_map(|kind| {
                self.0
                    .iter()
                    .filter(move |p| p.param_kind == Some(kind))
                    .map(|p| p.name.clone())
            })
            .collect();
        [positional, keywords, catch_alls].concat()
    }

    /// Names of required parameters the `after` side asks for that this side did not require.
    pub(crate) fn added_required_by(&self, after: &Parameters) -> Vec<String> {
        let old_required: Vec<&ParamRow> = self
            .positional()
            .into_iter()
            .filter(|p| !p.optional)
            .collect();
        let new_required: Vec<&ParamRow> = after
            .positional()
            .into_iter()
            .filter(|p| !p.optional)
            .collect();
        let positional: Vec<String> = if new_required.len() > old_required.len() {
            vec![new_required[old_required.len()].name.clone()]
        } else {
            Vec::new()
        };
        let old_keywords = self.keywords();
        let keywords = after
            .keywords()
            .into_iter()
            .filter(|kw| !kw.optional)
            .filter(|kw| {
                !old_keywords
                    .iter()
                    .any(|old| old.name == kw.name && !old.optional)
            })
            .map(|kw| kw.name.clone());
        [positional, keywords.collect()].concat()
    }

    /// Parameters whose declared type text differs from this side to `after`, as (name, old type,
    /// new type). Positional parameters are compared by position and only when the count is the
    /// same; keywords by name.
    pub(crate) fn type_changes(
        &self,
        conn: &Connection,
        after: &Parameters,
    ) -> Result<Vec<(String, String, String)>> {
        let (old_pos, new_pos) = (self.positional(), after.positional());
        let by_position: Vec<Change<&ParamRow>> = if old_pos.len() == new_pos.len() {
            old_pos
                .into_iter()
                .zip(new_pos)
                .map(|(o, n)| Change::pair(o, n))
                .collect()
        } else {
            Vec::new()
        };
        let by_name: Vec<Change<&ParamRow>> = self
            .keywords()
            .into_iter()
            .filter_map(|kw| after.named(&kw.name).map(|n| Change::pair(kw, n)))
            .collect();
        by_position
            .into_iter()
            .chain(by_name)
            .filter_map(|c| match (c.old.type_id, c.new.type_id) {
                (Some(a), Some(b)) => Some((c.new.name.clone(), a, b)),
                _ => None,
            })
            .map(|(name, a, b)| -> Result<Option<(String, String, String)>> {
                let old_text = schema::type_row(conn, a)?.text;
                let new_text = schema::type_row(conn, b)?.text;
                Ok((old_text != new_text).then(|| (name, old_text, new_text)))
            })
            .collect::<Result<Vec<Option<(String, String, String)>>>>()
            .map(|found| found.into_iter().flatten().collect())
    }
}
