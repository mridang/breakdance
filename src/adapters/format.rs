use anyhow::{Result, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    Json,
    Html,
    Xml,
}

impl InputFormat {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "json" => Ok(Self::Json),
            "html" => Ok(Self::Html),
            "xml" => Ok(Self::Xml),
            other => bail!("unknown input format {other}; expected json, html or xml"),
        }
    }

    pub fn detect(name: Option<&str>, text: &str) -> Self {
        let ext = name
            .and_then(|n| n.rsplit_once('.'))
            .map(|(_, e)| e.to_ascii_lowercase());
        let head = text.trim_start();
        match ext.as_deref() {
            Some("html" | "htm") => Self::Html,
            Some("json") => Self::Json,
            Some("xml") => Self::Xml,
            _ if head.starts_with("<?xml") => Self::Xml,
            _ if head.starts_with('<') => Self::Html,
            _ => Self::Json,
        }
    }
}
