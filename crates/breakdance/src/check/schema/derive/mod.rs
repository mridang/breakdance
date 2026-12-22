//! Derives the public-API sets, the member edges and the leak targets from the loaded rows.

mod api;
mod leaks;
mod members;
mod visible;

use rusqlite::Connection;
use sea_query::{InsertStatement, IntoIden, IntoTableRef, Query, SelectStatement};

/// Fills base_public, api_sym, hidden_sym, the `member` edges and leak_target.
pub fn derive(conn: &Connection) -> rusqlite::Result<()> {
    visible::base_public(conn)?;
    api::api_and_hidden(conn)?;
    members::members(conn)?;
    leaks::leak_targets(conn)
}

/// An INSERT of the rows of `select` into the `columns` of `table`, which `select` lists in the
/// same order.
fn insert_select<T, C>(
    table: T,
    columns: impl IntoIterator<Item = C>,
    select: SelectStatement,
) -> InsertStatement
where
    T: IntoTableRef,
    C: IntoIden,
{
    Query::insert()
        .into_table(table)
        .columns(columns)
        .select_from(select)
        .expect("the select lists the inserted columns")
        .to_owned()
}
