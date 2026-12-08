use anyhow::{Result, bail};

/// The input format the adapters read: the HTML a language's documentation tool writes, or the JSON
/// some of them write beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    /// The HTML pages a language's documentation tool writes.
    Html,
    /// The JSON documents a language's documentation tool writes, such as DocC's render JSON.
    Json,
}

impl InputFormat {
    /// Parses a `--format` value, which is `html` or `json`.
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "html" => Ok(Self::Html),
            "json" => Ok(Self::Json),
            other => bail!("unknown input format {other}; expected html or json"),
        }
    }
}
