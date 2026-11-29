use super::Store;
use super::db;
use super::schema;
use super::select_values::sel_values;
use crate::model::{Snapshot, SourceInfo, Unresolved};
use anyhow::{Context, Result};
use sea_query::{Expr, ExprTrait, Order, Query};

impl Store {
    /// Rebuilds the snapshot of a revision from its rows (the raw blob is not read).
    pub fn snapshot(&self, id: i64) -> Result<Snapshot> {
        let (language, package, schema_version, tool, tool_version, format_version) =
            db::fetch_one(
                &self.conn,
                Query::select()
                    .columns([
                        schema::Revision::Language,
                        schema::Revision::Package,
                        schema::Revision::SchemaVersion,
                        schema::Revision::Tool,
                        schema::Revision::ToolVersion,
                        schema::Revision::FormatVersion,
                    ])
                    .from(schema::Revision::Table)
                    .and_where(Expr::col(schema::Revision::Id).eq(id)),
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, u32>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, Option<String>>(5)?,
                    ))
                },
            )?
            .with_context(|| format!("no revision {id} in the store"))?;
        let mut symbols = self.read_symbols(id)?;
        self.read_words(id, &mut symbols)?;
        self.read_type_params(id, &mut symbols)?;
        self.read_params(id, &mut symbols)?;
        self.read_type_refs(id, &mut symbols)?;
        let unresolved = db::fetch(
            &self.conn,
            Query::select()
                .columns([schema::Unresolved::Symbol, schema::Unresolved::Reason])
                .from(schema::Unresolved::Table)
                .and_where(Expr::col(schema::Unresolved::RevisionId).eq(id))
                .order_by(schema::Unresolved::Position, Order::Asc),
            |r| {
                Ok(Unresolved {
                    symbol: r.get(0)?,
                    reason: r.get(1)?,
                })
            },
        )?;
        Ok(Snapshot {
            schema_version,
            language,
            package,
            source: SourceInfo {
                tool,
                tool_version,
                format_version,
            },
            symbols,
            unresolved,
        })
    }

    /// Every stored text value of a revision (columns and extras), for the losslessness audit.
    pub fn values(&self, revision: i64) -> Result<Vec<String>> {
        let rows = db::fetch(&self.conn, &sel_values(revision), |r| {
            r.get::<_, Option<String>>(0)
        })?;
        Ok(rows.into_iter().flatten().collect())
    }
}
