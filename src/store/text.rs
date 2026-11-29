use crate::adapters::InputFormat;
use anyhow::{Context, Result, bail};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};

pub(super) fn to_text<T: Serialize>(v: &T) -> Result<String> {
    match serde_json::to_value(v)? {
        serde_json::Value::String(s) => Ok(s),
        other => bail!("enum did not serialise to a string: {other}"),
    }
}

pub(super) fn from_text<T: DeserializeOwned>(s: &str) -> Result<T> {
    serde_json::from_value(serde_json::Value::String(s.to_string()))
        .with_context(|| format!("unknown stored value {s}"))
}

pub fn format_text(f: InputFormat) -> &'static str {
    match f {
        InputFormat::Json => "json",
        InputFormat::Html => "html",
        InputFormat::Xml => "xml",
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
