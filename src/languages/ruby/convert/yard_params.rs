//! Classifies YARD's parameter names by their prefix: block, keyword catch-all, catch-all, keyword,
//! or positional.

use crate::languages::ruby::dump::YParam;
use crate::model::ParamKind;

/// A YARD parameter as (stripped name, kind, default).
pub(crate) type YardParam = (String, ParamKind, Option<String>);

/// Classifies each YARD parameter by its name, keeping its default.
pub(crate) fn classify(yp: &[YParam]) -> Vec<YardParam> {
    yp.iter()
        .map(|p| {
            let n = p.name.as_str();
            if let Some(x) = n.strip_prefix('&') {
                (x.to_string(), ParamKind::Block, None)
            } else if let Some(x) = n.strip_prefix("**") {
                (x.to_string(), ParamKind::KeywordVariadic, None)
            } else if let Some(x) = n.strip_prefix('*') {
                (x.to_string(), ParamKind::Variadic, None)
            } else if let Some(x) = n.strip_suffix(':') {
                (x.to_string(), ParamKind::KeywordOnly, p.default.clone())
            } else {
                (n.to_string(), ParamKind::Positional, p.default.clone())
            }
        })
        .collect()
}
