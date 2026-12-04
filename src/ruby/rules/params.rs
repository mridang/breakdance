//! Picks out the positional, keyword and catch-all parameters of a callable, and pairs parameters
//! by name.

use crate::ir::schema::ParamRow;
use crate::ir::vocab::ParamKind;

/// The positional parameters of a callable, required and optional.
pub(crate) fn positional(params: &[ParamRow]) -> Vec<&ParamRow> {
    params
        .iter()
        .filter(|p| {
            matches!(
                p.param_kind,
                Some(ParamKind::PositionalOnly | ParamKind::PositionalOrKeyword)
            )
        })
        .collect()
}

/// The keyword-only parameters of a callable.
pub(crate) fn keywords(params: &[ParamRow]) -> Vec<&ParamRow> {
    params
        .iter()
        .filter(|p| p.param_kind == Some(ParamKind::KeywordOnly))
        .collect()
}

/// True when a callable has a parameter of the given kind.
pub(crate) fn has(params: &[ParamRow], kind: ParamKind) -> bool {
    params.iter().any(|p| p.param_kind == Some(kind))
}

/// The parameter of the same name on the other side, when there is one.
pub(crate) fn same_name<'a>(name: &str, after: &'a [ParamRow]) -> Option<&'a ParamRow> {
    after.iter().find(|p| p.name == name)
}
