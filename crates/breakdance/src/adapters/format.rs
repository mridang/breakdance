use anyhow::{Result, bail};

/// The input format the adapters read. Every language reads the HTML its documentation tool writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    /// The HTML pages a language's documentation tool writes.
    Html,
}

impl InputFormat {
    /// Parses a `--format` value, which can only be `html`.
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "html" => Ok(Self::Html),
            other => bail!("unknown input format {other}; expected html"),
        }
    }
}
