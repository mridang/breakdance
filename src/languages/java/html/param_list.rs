//! The parameter list of a signature: `(@A T name, U... rest)` as its text reads.

use super::annotations::Annotations;
use super::type_text::TypeText;
use crate::languages::java::dump::JParam;

/// The parameters of one signature, and whether the last one is variadic.
pub(crate) struct ParamList {
    pub(crate) params: Vec<JParam>,
    pub(crate) variadic: bool,
}

impl ParamList {
    /// Parses the text inside the parentheses: `@A T name` or `T... name`, comma separated.
    pub(crate) fn parse(inner: &str) -> Self {
        let mut params = Vec::new();
        let mut variadic = false;
        for part in TypeText::split_outside(inner, ',') {
            let (annotations, rest) = Annotations::take(&part);
            let rest = rest.strip_prefix("final ").unwrap_or(rest);
            let Some((ty, name)) = rest.rsplit_once(' ') else {
                continue;
            };
            let mut ty = TypeText::normalize(ty);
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
        Self { params, variadic }
    }
}
