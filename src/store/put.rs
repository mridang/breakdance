use super::revision_row::write_revision;
use super::schema;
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
        Store::write_files(&tx, rev, snapshot)?;
        write_symbols(&tx, rev, snapshot)?;
        write_unresolved(&tx, rev, snapshot)?;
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

impl Store {
    /// Stores each distinct file the symbols are declared in once, in the order the symbols first
    /// name them, so every symbol row can point at its file by position.
    fn write_files(tx: &Transaction, rev: i64, snapshot: &Snapshot) -> Result<()> {
        let paths: Vec<&str> = snapshot
            .symbols
            .iter()
            .filter_map(|s| s.location.as_ref().map(|l| l.file.as_str()))
            .collect();
        let distinct: Vec<&str> = paths
            .iter()
            .enumerate()
            .filter(|(i, path)| !paths[..*i].contains(path))
            .map(|(_, path)| *path)
            .collect();
        distinct.iter().zip(0i64..).try_for_each(|(path, pos)| {
            db::exec(
                tx,
                Query::insert()
                    .into_table(schema::SourceFile::Table)
                    .columns([
                        schema::SourceFile::RevisionId,
                        schema::SourceFile::Position,
                        schema::SourceFile::Path,
                    ])
                    .values_panic([rev.into(), pos.into(), path.to_string().into()]),
            )
            .map(|_| ())
        })?;
        Ok(())
    }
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
