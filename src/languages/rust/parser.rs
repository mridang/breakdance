//! Public entry point of the Rust adapter: the HTML pages that stable `cargo doc` writes.

use super::convert;
use crate::model::Snapshot;
use anyhow::Result;

/// Convert the HTML pages stable `cargo doc` writes for one crate into a [`Snapshot`]. Pass every
/// `.html` file under `target/doc/<crate>/`; pages that are not rustdoc pages are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    convert::adapt(pages)
}
