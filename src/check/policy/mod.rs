//! The user policy (TOML) and the per-language defaults that sit under it.

mod allow;
mod glob;
mod rules;
mod section;
#[cfg(test)]
mod tests;

pub use rules::InternalRules;

use anyhow::{Context, Result};
use section::{File, Section};
use std::{fs, path::Path};

#[derive(Debug, Clone, Default)]
/// A policy: the allow list and the public-API and internal markers.
pub struct Policy {
    section: Section,
}

impl Policy {
    /// Parses a policy from TOML text.
    pub fn parse(text: &str) -> Result<Policy> {
        let file: File = toml::from_str(text).map_err(|e| anyhow::anyhow!("{}", e.message()))?;
        Ok(Policy {
            section: file.policy,
        })
    }

    /// Reads and parses a policy file.
    pub fn load(path: &Path) -> Result<Policy> {
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Policy::parse(&text).with_context(|| format!("policy {}", path.display()))
    }

    /// Explicit mode: the public API is the marked symbols only.
    pub fn explicit(&self) -> bool {
        !self.section.public_api_markers.is_empty()
    }

    /// The markers that switch on explicit mode.
    pub fn public_api_markers(&self) -> &[String] {
        &self.section.public_api_markers
    }
}
