//! A parameter read from a CLR uid, and its parsing.

use crate::languages::dotnet::text::brackets::skip_attrs;
use crate::languages::dotnet::text::split::top_level_eq;

#[derive(Default, Clone)]
pub(crate) struct CParam {
    pub(crate) modifier: Option<String>,
    pub(crate) default: Option<String>,
    pub(crate) this: bool,
}

/// One parameter of the C# text: its modifier, receiver flag and default value.
pub(crate) fn c_param(item: &str) -> CParam {
    let mut s = skip_attrs(item).trim();
    let mut p = CParam::default();
    loop {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let tok = &s[..end];
        match tok {
            "ref" | "out" | "in" | "params" if p.modifier.is_none() => {
                p.modifier = Some(tok.to_string());
            }
            "this" => p.this = true,
            "scoped" | "readonly" => {}
            _ => break,
        }
        s = s[end..].trim_start();
    }
    if let Some(eq) = top_level_eq(s) {
        p.default = Some(s[eq + 1..].trim().to_string());
    }
    p
}
