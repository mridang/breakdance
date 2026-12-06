//! Derives the public-API sets, the member edges and the leak targets from the loaded rows.

mod api;
mod leaks;
mod members;
mod visible;

use rusqlite::Connection;

/// Fills base_public, api_sym, hidden_sym, the `member` edges and leak_target.
pub fn derive(conn: &Connection) -> rusqlite::Result<()> {
    visible::base_public(conn)?;
    api::api_and_hidden(conn)?;
    members::members(conn)?;
    leaks::leak_targets(conn)
}
