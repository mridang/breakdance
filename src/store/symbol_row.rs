use super::db;
use super::schema;
use super::text::to_text;
use crate::model::Symbol;
use anyhow::Result;
use rusqlite::Transaction;
use sea_query::{Expr, ExprTrait, Query, SimpleExpr};

pub(super) fn write_symbol_row(tx: &Transaction, rev: i64, pos: i64, s: &Symbol) -> Result<()> {
    let dep = s.deprecated.as_ref();
    let extra = (!s.ext.is_empty())
        .then(|| serde_json::to_string(&s.ext))
        .transpose()?;
    db::exec(
        tx,
        Query::insert()
            .into_table(schema::Symbol::Table)
            .columns([
                schema::Symbol::RevisionId,
                schema::Symbol::Position,
                schema::Symbol::Id,
                schema::Symbol::Kind,
                schema::Symbol::Visibility,
                schema::Symbol::Name,
                schema::Symbol::Parent,
                schema::Symbol::Internal,
                schema::Symbol::Docs,
                schema::Symbol::Value,
                schema::Symbol::HasSignature,
                schema::Symbol::Deprecated,
                schema::Symbol::DeprecatedMessage,
                schema::Symbol::DeprecatedSince,
                schema::Symbol::DeprecatedForRemoval,
                schema::Symbol::ExtraJson,
                schema::Symbol::FilePos,
                schema::Symbol::Line,
            ])
            .values_panic([
                rev.into(),
                pos.into(),
                s.id.clone().into(),
                to_text(&s.kind)?.into(),
                to_text(&s.visibility)?.into(),
                s.name.clone().into(),
                s.parent.clone().into(),
                s.internal.into(),
                s.docs.clone().into(),
                s.value.clone().into(),
                s.signature.is_some().into(),
                dep.is_some().into(),
                dep.and_then(|d| d.message.clone()).into(),
                dep.and_then(|d| d.since.clone()).into(),
                dep.is_some_and(|d| d.for_removal).into(),
                extra.into(),
                FilePos::of(rev, s),
                s.location.as_ref().and_then(|l| l.line).into(),
            ]),
    )?;

    Ok(())
}

/// The file a symbol row points at.
struct FilePos;

impl FilePos {
    /// The position of the symbol's file among the revision's `source_file` rows, found by path
    /// through the `(revision_id, path)` unique key, or null for a symbol with no location.
    fn of(rev: i64, s: &Symbol) -> SimpleExpr {
        match &s.location {
            None => Expr::value(Option::<i64>::None),
            Some(location) => Expr::expr(
                Query::select()
                    .column(schema::SourceFile::Position)
                    .from(schema::SourceFile::Table)
                    .and_where(Expr::col(schema::SourceFile::RevisionId).eq(rev))
                    .and_where(Expr::col(schema::SourceFile::Path).eq(location.file.clone()))
                    .to_owned(),
            )
            .into(),
        }
    }
}
