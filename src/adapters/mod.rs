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

pub const XML_LANGUAGES: &[&str] = &["php"];

#[cfg(test)]
pub fn adapt(language: &str, input: &str) -> anyhow::Result<crate::model::Snapshot> {
    adapt_with(language, InputFormat::detect(None, input), &[input])
}
