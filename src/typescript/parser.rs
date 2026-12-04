//! Entry point that reads TypeDoc HTML pages into a TypeScript snapshot.

use super::html::adapt_html as read_html;
use crate::model::*;
use anyhow::Result;

/// Parses one or more TypeDoc HTML pages into a snapshot, failing when no declaration page is among
/// them.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    read_html(pages)
}
