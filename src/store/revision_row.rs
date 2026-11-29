use super::RawInput;
use super::db;
use super::schema;
use super::text::{format_text, sha256_hex};
use super::time::now_utc;
use crate::adapters::InputFormat;
use crate::model::Snapshot;
use anyhow::Result;
use rusqlite::Transaction;
use sea_query::Query;

pub(super) fn write_revision(
    tx: &Transaction,
    snapshot: &Snapshot,
    format: InputFormat,
    inputs: &[RawInput],
) -> Result<i64> {
    let blob: Vec<u8> = inputs
        .iter()
        .flat_map(|i| i.bytes.iter().copied())
        .collect();
    let names: Vec<&str> = inputs.iter().map(|i| i.name.as_str()).collect();
    let lengths: Vec<usize> = inputs.iter().map(|i| i.bytes.len()).collect();

    db::exec(
        &tx,
        Query::insert()
            .into_table(schema::Revision::Table)
            .columns([
                schema::Revision::Language,
                schema::Revision::SourceFormat,
                schema::Revision::Tool,
                schema::Revision::CreatedAt,
                schema::Revision::Sha256,
                schema::Revision::RawBlob,
                schema::Revision::InputNames,
                schema::Revision::InputLengths,
                schema::Revision::Package,
                schema::Revision::SchemaVersion,
                schema::Revision::ToolVersion,
                schema::Revision::FormatVersion,
            ])
            .values_panic([
                snapshot.language.clone().into(),
                format_text(format).into(),
                snapshot.source.tool.clone().into(),
                now_utc().into(),
                sha256_hex(&blob).into(),
                blob.into(),
                serde_json::to_string(&names)?.into(),
                serde_json::to_string(&lengths)?.into(),
                snapshot.package.clone().into(),
                snapshot.schema_version.into(),
                snapshot.source.tool_version.clone().into(),
                snapshot.source.format_version.clone().into(),
            ]),
    )?;

    let rev = tx.last_insert_rowid();
    Ok(rev)
}
