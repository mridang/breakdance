//! Reads the package identity, meaning import path, name and visibility, from a page header.

use crate::base::html::Page;
use anyhow::{Result, anyhow};

/// Returns the import path, package name and visibility of the page, or an error when no import
/// path is present.
pub fn package_identity(page: &Page, title: &str) -> Result<(String, String, &'static str)> {
    let from_header = page
        .first_text("[data-test-id=\"UnitHeader-importPath\"]")?
        .map(|t| {
            t.split_once(':')
                .map_or(t.clone(), |(_, r)| r.trim().to_string())
        });
    let parts: Vec<&str> = title.split(" - ").collect();
    let path = from_header
        .or_else(|| {
            parts
                .get(1)
                .filter(|_| parts.len() >= 3)
                .map(|p| p.to_string())
        })
        .filter(|p| !p.is_empty())
        .ok_or_else(|| anyhow!("go HTML page has no import path (pkg.go.dev layout)"))?;
    let name = parts
        .first()
        .and_then(|t| t.strip_suffix(" package"))
        .map(String::from)
        .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(&path).to_string());
    let vis = if path.split('/').any(|s| s == "internal") {
        "internal"
    } else {
        "public"
    };
    Ok((path, name, vis))
}
