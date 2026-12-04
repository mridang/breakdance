//! Parses a TypeDoc signature line into names, optionality, rest markers and types.

use super::*;

/// Parses one signature as TypeDoc prints it: `name?<T>(a: X, b?: Y): Z`, `name: T = v`,
/// `[key: K]: V`, `get name(): T`, `new Name<T>(...): Name<T>`.
pub(crate) fn parse_sig(text: &str) -> HtmlSig {
    let mut t = text.trim();
    let mut sig = HtmlSig::default();
    if t.starts_with('[') {
        if let Some(c) = close_of(t, 0) {
            sig.index_key = Some(t[1..c].trim().to_string());
            sig.ty = t[c + 1..]
                .trim_start()
                .strip_prefix(':')
                .map(collapse_whitespace);
        }
        return sig;
    }
    for kw in ["get ", "set ", "new "] {
        if let Some(r) = t.strip_prefix(kw) {
            t = r;
            break;
        }
    }
    let end = t.find(['<', '(', ':', '?', '=', ' ']).unwrap_or(t.len());
    let mut rest = &t[end..];
    if let Some(r) = rest.strip_prefix('?') {
        sig.optional = true;
        rest = r;
    }
    if rest.starts_with('<')
        && let Some(c) = close_of(rest, 0)
    {
        sig.tparams = Some(rest[..=c].to_string());
        rest = &rest[c + 1..];
    }
    if rest.starts_with('(') {
        if let Some(c) = close_of(rest, 0) {
            sig.params = Some(parse_params(&rest[1..c]));
            sig.ty = rest[c + 1..]
                .trim_start()
                .strip_prefix(':')
                .map(collapse_whitespace);
        }
    } else if let Some(r) = rest.strip_prefix(':') {
        let r = r.trim_start();
        match find_top(r, " = ") {
            Some(i) => {
                sig.ty = Some(collapse_whitespace(&r[..i]));
                sig.value = Some(collapse_whitespace(&r[i + 3..]));
            }
            None => sig.ty = Some(collapse_whitespace(r)),
        }
    }
    sig
}

pub(crate) fn parse_params(s: &str) -> Vec<HtmlParam> {
    split_top(s, b',')
        .into_iter()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (rest, p) = match p.strip_prefix("...") {
                Some(r) => (true, r),
                None => (false, p),
            };
            let end = p.find([':', '?']).unwrap_or(p.len());
            let after = &p[end..];
            let (optional, after) = match after.strip_prefix('?') {
                Some(r) => (true, r),
                None => (false, after),
            };
            HtmlParam {
                name: p[..end].trim().to_string(),
                rest,
                optional,
                ty: after.strip_prefix(':').map(collapse_whitespace),
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
