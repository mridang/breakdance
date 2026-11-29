use super::revision_row::write_revision;
use super::scalars::top_level_scalars;
use super::schema;
use super::schema::SnapshotExtra;
use super::write_symbol::write_symbol;
use super::{RawInput, Store, db};
use crate::adapters::InputFormat;
use crate::model::Snapshot;
use anyhow::Result;
use rusqlite::Transaction;
use sea_query::Query;

impl Store {
    /// Stores the raw inputs and every row of the snapshot; returns the new revision id.
    pub fn put(
        &mut self,
        snapshot: &Snapshot,
        format: InputFormat,
        inputs: &[RawInput],
    ) -> Result<i64> {
        let tx = self.conn.transaction()?;
        let rev = write_revision(&tx, snapshot, format, inputs)?;
        write_symbols(&tx, rev, snapshot)?;
        write_unresolved(&tx, rev, snapshot)?;
        write_extras(&tx, rev, format, inputs)?;
        tx.commit()?;
        Ok(rev)
    }
}

fn write_symbols(tx: &Transaction, rev: i64, snapshot: &Snapshot) -> Result<()> {
    let mut next_ref = 0i64;

    for (pos, s) in snapshot.symbols.iter().enumerate() {
        write_symbol(&tx, rev, pos as i64, s, &mut next_ref)?;
    }

    Ok(())
}

fn write_unresolved(tx: &Transaction, rev: i64, snapshot: &Snapshot) -> Result<()> {
    for (pos, u) in snapshot.unresolved.iter().enumerate() {
        db::exec(
            &tx,
            Query::insert()
                .into_table(schema::Unresolved::Table)
                .columns([
                    schema::Unresolved::RevisionId,
                    schema::Unresolved::Position,
                    schema::Unresolved::Symbol,
                    schema::Unresolved::Reason,
                ])
                .values_panic([
                    rev.into(),
                    (pos as i64).into(),
                    u.symbol.clone().into(),
                    u.reason.clone().into(),
                ]),
        )?;
    }

    Ok(())
}

fn write_extras(
    tx: &Transaction,
    rev: i64,
    format: InputFormat,
    inputs: &[RawInput],
) -> Result<()> {
    for (key, value) in top_level_scalars(format, inputs) {
        db::exec(
            &tx,
            Query::insert()
                .into_table(SnapshotExtra::Table)
                .columns([
                    SnapshotExtra::RevisionId,
                    SnapshotExtra::Key,
                    SnapshotExtra::Value,
                ])
                .values_panic([
                    rev.into(),
                    key.into(),
                    serde_json::to_string(&value)?.into(),
                ]),
        )?;
    }

    Ok(())
}
