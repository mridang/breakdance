//! Reads one RBS method parameter: its kind, name, type text and whether it is optional.

use crate::model::ParamKind;
use crate::ruby::text::split_name;

/// One parameter of an RBS method type, before it is matched with YARD.
pub(crate) struct PParam {
    pub(crate) name: Option<String>,
    pub(crate) kind: ParamKind,
    pub(crate) ty: String,
    pub(crate) optional: bool,
}

/// Parses one RBS method parameter, such as `?name: Type`, `*rest` or `**opts`.
pub(crate) fn parse_param(p: &str) -> PParam {
    let mut t = p.trim();
    let mut optional = false;
    if let Some(x) = t.strip_prefix('?') {
        optional = true;
        t = x.trim_start();
    }
    if t == "..." {
        return PParam {
            name: Some("...".into()),
            kind: ParamKind::Variadic,
            ty: "untyped".into(),
            optional,
        };
    }
    let kind;
    if let Some(x) = t.strip_prefix("**") {
        kind = ParamKind::KeywordVariadic;
        t = x.trim_start();
    } else if let Some(x) = t.strip_prefix('*') {
        kind = ParamKind::Variadic;
        t = x.trim_start();
    } else {
        let n = t
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '?' || c == '!'))
            .unwrap_or(t.len());
        let rest = &t[n..];
        if n > 0 && rest.starts_with(':') && !rest[1..].starts_with(':') {
            return PParam {
                name: Some(t[..n].to_string()),
                kind: ParamKind::KeywordOnly,
                ty: rest[1..].trim().to_string(),
                optional,
            };
        }
        kind = ParamKind::Positional;
    }
    let (ty, name) = split_name(t);
    PParam {
        name,
        kind,
        ty,
        optional: optional || kind != ParamKind::Positional,
    }
}
