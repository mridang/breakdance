//! Reads C# language names and uids from the raw model.

use crate::dotnet::raw::node::{Lang, Syntax};
use serde_json::Value;

pub(crate) fn csharp(lang: &[Lang]) -> &str {
    lang.iter()
        .find(|l| l.lang == "csharp")
        .map_or("", |l| l.value.as_str())
}

pub(crate) fn content_csharp(syntax: &Option<Syntax>) -> &str {
    syntax.as_ref().map_or("", |s| csharp(&s.content))
}

pub(crate) fn uid_of(v: &Value) -> Option<&str> {
    match v {
        Value::String(s) => Some(s),
        Value::Object(o) => o.get("uid").and_then(Value::as_str),
        _ => None,
    }
}

pub(crate) fn arg_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
