use super::Store;
use super::db;
use super::schema;
use anyhow::{Context, Result};
use sea_query::{Expr, Func, Query};

impl Store {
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
