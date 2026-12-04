//! Parses type parameter lists and type references written in signature text.

use super::*;

/// `<T extends X = Y, U>` into type parameters.
pub(crate) fn parse_tparams(text: &str) -> Vec<TypeParam> {
    let Some(inner) = text
        .trim()
        .strip_prefix('<')
        .and_then(|x| x.strip_suffix('>'))
    else {
        return vec![];
    };
    split_top(inner, b',')
        .into_iter()
        .filter_map(|item| {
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
                let cut = find_top(r, " = ").unwrap_or(r.len());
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
        })
        .collect()
}

pub(crate) fn type_ref(text: &str, scope: &[String]) -> TypeRef {
    let origin = if scope.iter().any(|s| s == text) {
        Origin::TypeParam
    } else {
        Origin::Unknown
    };
    TypeRef {
        text: text.to_string(),
        origin,
        target: None,
        args: vec![],
        nullable: None,
    }
}

#[cfg(test)]
#[path = "tparams.test.rs"]
mod tests;
