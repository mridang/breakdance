//! Parameters of a phpDocumentor HTML signature block, shared by methods and functions.

use scraper::ElementRef;
use serde_json::{Value, json};

use super::select::*;
use super::types::*;

/// Parameters of a signature block in declaration order, shared by methods and functions.
pub(crate) fn params_of(sig: Option<ElementRef>) -> Vec<Value> {
    let mut params = vec![];
    if let Some(s) = sig {
        for (i, a) in s
            .select(&sel(".phpdocumentor-signature__argument"))
            .enumerate()
        {
            let full = norm_text(a);
            let pname = a
                .select(&sel(".phpdocumentor-signature__argument__name"))
                .next()
                .map(norm_text)
                .unwrap_or_default()
                .trim_start_matches('$')
                .to_string();
            let ptype = a
                .select(&sel(".phpdocumentor-signature__argument__type"))
                .next()
                .map(type_text)
                .unwrap_or_default();
            let default = a.text().collect::<String>();
            let raw_default = default
                .split_once('=')
                .map(|(_, d)| d.trim().trim_end_matches(']').trim().to_string());
            let raw_default = raw_default.filter(|d| !d.is_empty());
            params.push(json!({
                "name": pname,
                "position": i,
                "type": ty(&ptype),
                "optional": full.contains('[') || raw_default.is_some(),
                "variadic": full.contains("..."),
                "byRef": full.contains('&'),
                "promoted": false,
                "default": raw_default.map(|d| json!({ "const": d })),
                "attributes": [],
            }));
        }
    }
    params
}
