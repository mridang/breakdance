//! Signature text as TypeDoc prints it: the parsed name, optionality, type parameters, parameters,
//! types and values. The bracket scanning is the core `Brackets` scanner: it never counts a bracket
//! inside a string literal, and `=>` is not a closing bracket.

use crate::base::html::{Brackets, collapse_whitespace, parameter_parts};
use crate::model::{TypeParam, TypeRef};

/// The bracket scan every TypeDoc signature is read with: round, square, curly and angle brackets,
/// with `=>` closing nothing. The `->` arrow the core scan also skips does not occur in TypeScript.
fn scan() -> Brackets {
    Brackets::with_angles(&["->", "=>"])
}

/// One signature's parsed text: optionality, type parameters, parameters, types and values.
#[derive(Default, Clone)]
pub(crate) struct SigText {
    pub(crate) optional: bool,
    pub(crate) tparams: Option<String>,
    /// `None` for a property, variable or alias; `Some` for anything callable.
    pub(crate) params: Option<Vec<ParamText>>,
    /// Property/variable/alias type, or the return type of a callable.
    pub(crate) ty: Option<String>,
    pub(crate) value: Option<String>,
    /// Inside `[...]` of an index signature.
    pub(crate) index_key: Option<String>,
}

impl SigText {
    /// The keywords a signature may start with, which name no part of the signature.
    const KEYWORDS: [&'static str; 3] = ["get ", "set ", "new "];

    /// Parses one signature as TypeDoc prints it: `name?<T>(a: X, b?: Y): Z`, `name: T = v`,
    /// `[key: K]: V`, `get name(): T`, `new Name<T>(...): Name<T>`.
    pub(crate) fn parse(text: &str) -> Self {
        let t = text.trim();
        if t.starts_with('[') {
            return index_signature(t);
        }
        let t = Self::KEYWORDS
            .iter()
            .find_map(|kw| t.strip_prefix(kw))
            .unwrap_or(t);
        let end = t.find(['<', '(', ':', '?', '=', ' ']).unwrap_or(t.len());
        let (optional, rest) = match t[end..].strip_prefix('?') {
            Some(r) => (true, r),
            None => (false, &t[end..]),
        };
        let (tparams, rest) = match rest
            .starts_with('<')
            .then(|| scan().matching_close(rest, 0))
            .flatten()
        {
            Some(c) => (Some(rest[..=c].to_string()), &rest[c + 1..]),
            None => (None, rest),
        };
        let (params, ty, value) = if rest.starts_with('(') {
            match scan().matching_close(rest, 0) {
                Some(c) => (
                    Some(ParamText::parse_list(&rest[1..c])),
                    rest[c + 1..]
                        .trim_start()
                        .strip_prefix(':')
                        .map(collapse_whitespace),
                    None,
                ),
                None => (None, None, None),
            }
        } else if let Some(r) = rest.strip_prefix(':') {
            let r = r.trim_start();
            match scan().find_top(r, " = ") {
                Some(i) => (
                    None,
                    Some(collapse_whitespace(&r[..i])),
                    Some(collapse_whitespace(&r[i + 3..])),
                ),
                None => (None, Some(collapse_whitespace(r)), None),
            }
        } else {
            (None, None, None)
        };
        SigText {
            optional,
            tparams,
            params,
            ty,
            value,
            index_key: None,
        }
    }
}

/// The signature of an index signature `[key: K]: V`: its key and value type, or nothing when the
/// key bracket never closes.
fn index_signature(t: &str) -> SigText {
    match scan().matching_close(t, 0) {
        Some(c) => SigText {
            index_key: Some(t[1..c].trim().to_string()),
            ty: t[c + 1..]
                .trim_start()
                .strip_prefix(':')
                .map(collapse_whitespace),
            ..Default::default()
        },
        None => SigText::default(),
    }
}

/// One parameter as a signature's text prints it: `name?: T`, `...rest: T[]`.
#[derive(Clone)]
pub(crate) struct ParamText {
    pub(crate) name: String,
    pub(crate) rest: bool,
    pub(crate) optional: bool,
    pub(crate) ty: Option<String>,
}

impl ParamText {
    /// Parses the text between a signature's parentheses into its parameters. Empty parts are
    /// dropped, as `parameter_parts` drops them.
    pub(crate) fn parse_list(text: &str) -> Vec<Self> {
        parameter_parts(text)
            .iter()
            .map(|p| Self::parse(p))
            .collect()
    }

    /// Parses one parameter: its rest marker, name, optional marker and type text.
    fn parse(text: &str) -> Self {
        let (rest, p) = match text.strip_prefix("...") {
            Some(r) => (true, r),
            None => (false, text),
        };
        let end = p.find([':', '?']).unwrap_or(p.len());
        let after = &p[end..];
        let (optional, after) = match after.strip_prefix('?') {
            Some(r) => (true, r),
            None => (false, after),
        };
        Self {
            name: p[..end].trim().to_string(),
            rest,
            optional,
            ty: after.strip_prefix(':').map(collapse_whitespace),
        }
    }
}

/// The type parameter list a signature prints: `<T extends X = Y, U>`. Text that is not a list
/// gives none.
pub(crate) fn type_params(text: &str) -> Vec<TypeParam> {
    let Some(inner) = text
        .trim()
        .strip_prefix('<')
        .and_then(|x| x.strip_suffix('>'))
    else {
        return vec![];
    };
    parameter_parts(inner)
        .iter()
        .filter_map(|p| type_param(p))
        .collect()
}

/// One type parameter such as `in T extends X = Y`, with its bound and default.
fn type_param(item: &str) -> Option<TypeParam> {
    let item = item.trim();
    let item = item
        .strip_prefix("in ")
        .or_else(|| item.strip_prefix("out "))
        .or_else(|| item.strip_prefix("const "))
        .unwrap_or(item)
        .trim();
    let end = item
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(item.len());
    if end == 0 {
        return None;
    }
    let (bound, rest) = match item[end..].trim().strip_prefix("extends ") {
        Some(r) => {
            let cut = scan().find_top(r, " = ").unwrap_or(r.len());
            (Some(collapse_whitespace(&r[..cut])), r[cut..].trim())
        }
        None => (None, item[end..].trim()),
    };
    Some(TypeParam {
        name: item[..end].to_string(),
        bounds: bound.map(|b| vec![TypeRef::text(b)]).unwrap_or_default(),
        variance: None,
        default: rest
            .strip_prefix('=')
            .map(|d| TypeRef::text(collapse_whitespace(d))),
    })
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
