//! The `[policy]` table as it is read from TOML, and its defaults.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    #[serde(default)]
    pub(super) policy: Section,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Section {
    /// Globs (`*` matches any run of characters) for external types that may be exposed.
    #[serde(default)]
    pub(super) allow_external: Vec<String>,
    /// A non-empty list switches on explicit mode: only marked symbols are public API.
    #[serde(default)]
    pub(super) public_api_markers: Vec<String>,
    /// Extends the per-language defaults.
    #[serde(default)]
    pub(super) internal_markers: Vec<String>,
    /// Set to false to drop the per-language defaults and use `internal_markers` alone.
    #[serde(default = "yes")]
    pub(super) default_internal_markers: bool,
}

fn yes() -> bool {
    true
}

impl Default for Section {
    fn default() -> Self {
        Section {
            allow_external: vec![],
            public_api_markers: vec![],
            internal_markers: vec![],
            default_internal_markers: true,
        }
    }
}
