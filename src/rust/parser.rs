//! Public entry points of the Rust adapter: rustdoc JSON and the HTML pages that stable `cargo doc`
//! writes.

use super::{html, json};
use crate::model::Snapshot;
use anyhow::Result;

/// Convert rustdoc JSON (format_version 61) into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    json::adapt(input)
}

/// Convert the HTML pages stable `cargo doc` writes for one crate into a [`Snapshot`]. Pass every
/// `.html` file under `target/doc/<crate>/`; pages that are not rustdoc pages are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    html::adapt(pages)
}
