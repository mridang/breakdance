use super::Store;
use super::db;
use super::schema;
use anyhow::{Context, Result};
use sea_query::{Expr, Func, Query};

#[cfg(test)]
use super::schema::SnapshotExtra;
#[cfg(test)]
use sea_query::{ExprTrait, Order};
#[cfg(test)]
use std::collections::BTreeMap;

impl Store {
    #[cfg(test)]
    pub fn extras(&self, revision: i64) -> Result<BTreeMap<String, serde_json::Value>> {
        let rows = db::fetch(
            &self.conn,
            Query::select()
                .columns([SnapshotExtra::Key, SnapshotExtra::Value])
                .from(SnapshotExtra::Table)
                .and_where(Expr::col(SnapshotExtra::RevisionId).eq(revision))
                .order_by(SnapshotExtra::Key, Order::Asc),
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )?;
        let mut out = BTreeMap::new();
        for (k, v) in rows {
            out.insert(k, serde_json::from_str(&v)?);
        }
        Ok(out)
    }

    /// `latest` or a numeric id, checked to exist.
    pub fn resolve(&self, revision: &str) -> Result<i64> {
        let latest: Option<i64> = db::fetch_one(
            &self.conn,
            Query::select()
                .expr(Func::max(Expr::col(schema::Revision::Id)))
                .from(schema::Revision::Table),
            |r| r.get(0),
        )?
        .flatten();
        let id = if revision == "latest" {
            latest.context("the store has no revisions")?
        } else {
            revision
                .parse::<i64>()
                .with_context(|| format!("revision must be a number or `latest`: {revision}"))?
        };
        self.revision(id)?;
        Ok(id)
    }
}
