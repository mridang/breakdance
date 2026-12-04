//! Reads C# language names from the raw model.

use crate::languages::dotnet::raw::node::{Lang, Syntax};

pub(crate) fn csharp(lang: &[Lang]) -> &str {
    lang.iter()
        .find(|l| l.lang == "csharp")
        .map_or("", |l| l.value.as_str())
}

pub(crate) fn content_csharp(syntax: &Option<Syntax>) -> &str {
    syntax.as_ref().map_or("", |s| csharp(&s.content))
}
