use super::db;
use super::schema;
use super::text::to_text;
use crate::model::Symbol;
use anyhow::Result;
use rusqlite::Transaction;
use sea_query::Query;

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
            ]),
    )?;

    Ok(())
}
