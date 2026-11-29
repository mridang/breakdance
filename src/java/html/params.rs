//! Reads parameter lists and type parameter lists from javadoc signature text.

use super::split::{annotation_end, split_outside};
use super::text::ty_text;
use crate::java::dump::{JParam, JTypeParam};

/// Parameters from the text inside the parentheses: `@A T name` or `T... name`.
pub(crate) fn parse_params(inner: &str) -> (Vec<JParam>, bool) {
    let mut params = Vec::new();
    let mut variadic = false;
    for part in split_outside(inner, ',') {
        let mut rest = part.as_str();
        let mut annotations = Vec::new();
        while rest.starts_with('@') {
            let end = annotation_end(rest);
            annotations.push(rest[..end].to_string());
            rest = rest[end..].trim_start();
        }
        let rest = rest.strip_prefix("final ").unwrap_or(rest);
        let Some((ty, name)) = rest.rsplit_once(' ') else {
            continue;
        };
        let mut ty = ty_text(ty);
        if let Some(elem) = ty.strip_suffix("...") {
            ty = format!("{elem}[]");
            variadic = true;
        }
        params.push(JParam {
            name: name.to_string(),
            ty,
            annotations,
        });
    }
    (params, variadic)
}

/// Type parameters from `T extends A & B, U` (the text inside the angle brackets).
pub(crate) fn parse_type_params(inner: &str) -> Vec<JTypeParam> {
    split_outside(inner, ',')
        .into_iter()
        .map(|p| {
            let (name, bounds) = match p.split_once(" extends ") {
                Some((n, b)) => (n.trim().to_string(), split_outside(b, '&')),
                None => (p.clone(), Vec::new()),
            };
            JTypeParam {
                name,
                bounds: bounds.iter().map(|b| ty_text(b)).collect(),
            }
        })
        .collect()
}

/// The type parameters inside the first `<...>` of a name such as `Shapes<T extends X>`.
pub(crate) fn name_type_params(name: &str) -> Vec<JTypeParam> {
    match (name.find('<'), name.rfind('>')) {
        (Some(a), Some(b)) if b > a => parse_type_params(&name[a + 1..b]),
        _ => Vec::new(),
    }
}
