//! The header of a pkg.go.dev page: the import path shown in the unit header and the page title.

use super::identity::Identity;
use crate::base::html::Page;
use anyhow::{Result, anyhow};

/// The header of one page, read with the page title it was given.
pub struct PackageHeader<'a> {
    pub page: &'a Page,
    pub title: &'a str,
}

impl PackageHeader<'_> {
    /// The import path element of the unit header.
    const IMPORT_PATH: &'static str = "[data-test-id=\"UnitHeader-importPath\"]";

    /// The identity of the package, or an error when the page carries no import path.
    pub fn identity(&self) -> Result<Identity> {
        let parts: Vec<&str> = self.title.split(" - ").collect();
        let path = self
            .import_path_text()?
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
        Ok(Identity::new(path, name))
    }

    /// The import path shown in the header, without its label.
    fn import_path_text(&self) -> Result<Option<String>> {
        Ok(self
            .page
            .first_text(Self::IMPORT_PATH)?
            .map(|t| match t.split_once(':') {
                Some((_, rest)) => rest.trim().to_string(),
                None => t,
            }))
    }
}
