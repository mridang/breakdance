//! Parses the type parameter list a signature prints: `<T extends X = Y, U>`.

use super::sig_scan::SigScan;
use crate::base::html::collapse_whitespace;
use crate::model::{TypeParam, TypeRef};

/// The type parameter list of a declaration.
pub(crate) struct TypeParams;

impl TypeParams {
    /// `<T extends X = Y, U>` into type parameters; text that is not a list gives none.
    pub(crate) fn parse(text: &str) -> Vec<TypeParam> {
        let Some(inner) = text
            .trim()
            .strip_prefix('<')
            .and_then(|x| x.strip_suffix('>'))
        else {
            return vec![];
        };
        SigScan::new(inner)
            .split(b',')
            .into_iter()
            .filter_map(Self::parse_one)
            .collect()
    }

    fn parse_one(item: &str) -> Option<TypeParam> {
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
        let mut rest = item[end..].trim();
        let mut bound = None;
        if let Some(r) = rest.strip_prefix("extends ") {
            let cut = SigScan::new(r).find(" = ").unwrap_or(r.len());
            bound = Some(collapse_whitespace(&r[..cut]));
            rest = r[cut..].trim();
        }
        Some(TypeParam {
            name: item[..end].to_string(),
            bounds: bound.map(|b| vec![TypeRef::text(b)]).unwrap_or_default(),
            variance: None,
            default: rest
                .strip_prefix('=')
                .map(|d| TypeRef::text(collapse_whitespace(d))),
        })
    }
}

#[cfg(test)]
#[path = "type_params.test.rs"]
mod tests;
