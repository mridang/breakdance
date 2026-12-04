//! A signature as TypeDoc prints it, parsed into names, optionality, parameters and types.

use super::param_text::ParamText;
use super::sig_close::SigClose;
use super::sig_scan::SigScan;
use crate::base::html::collapse_whitespace;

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
    /// Parses one signature as TypeDoc prints it: `name?<T>(a: X, b?: Y): Z`, `name: T = v`,
    /// `[key: K]: V`, `get name(): T`, `new Name<T>(...): Name<T>`.
    pub(crate) fn parse(text: &str) -> Self {
        let mut t = text.trim();
        let mut sig = Self::default();
        if t.starts_with('[') {
            if let Some(c) = SigClose::of(t, 0) {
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
            && let Some(c) = SigClose::of(rest, 0)
        {
            sig.tparams = Some(rest[..=c].to_string());
            rest = &rest[c + 1..];
        }
        if rest.starts_with('(') {
            if let Some(c) = SigClose::of(rest, 0) {
                sig.params = Some(ParamText::parse_list(&rest[1..c]));
                sig.ty = rest[c + 1..]
                    .trim_start()
                    .strip_prefix(':')
                    .map(collapse_whitespace);
            }
        } else if let Some(r) = rest.strip_prefix(':') {
            let r = r.trim_start();
            match SigScan::new(r).find(" = ") {
                Some(i) => {
                    sig.ty = Some(collapse_whitespace(&r[..i]));
                    sig.value = Some(collapse_whitespace(&r[i + 3..]));
                }
                None => sig.ty = Some(collapse_whitespace(r)),
            }
        }
        sig
    }
}

#[cfg(test)]
#[path = "sig_text.test.rs"]
mod tests;
