mod dispatch;
mod format;
#[cfg(test)]
mod tests;

pub use dispatch::adapt_with;
pub use format::InputFormat;

pub const LANGUAGES: &[&str] = &[
    "java",
    "dotnet",
    "php",
    "python",
    "ruby",
    "typescript",
    "go",
    "rust",
    "swift",
    "dart",
];

/// The languages whose documentation tool writes JSON the adapters read.
pub const JSON_LANGUAGES: &[&str] = &["swift"];

pub const HTML_LANGUAGES: &[&str] = &[
    "go",
    "dart",
    "python",
    "typescript",
    "rust",
    "swift",
    "java",
    "ruby",
    "dotnet",
    "php",
];

#[cfg(test)]
pub fn adapt(language: &str, input: &str) -> anyhow::Result<crate::model::Snapshot> {
    adapt_with(language, InputFormat::Html, &[input])
}
