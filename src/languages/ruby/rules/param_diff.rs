//! Finds the parameters a caller can no longer pass, and the required parameters a caller must now
//! pass.

use super::params::{has, keywords, positional};
use crate::ir::schema::ParamRow;
use crate::ir::vocab::ParamKind;

/// Parameter names a caller can no longer pass, or whose catch-all went away.
pub(crate) fn removed_parameters(before: &[ParamRow], after: &[ParamRow]) -> Vec<String> {
    let mut out = Vec::new();
    let (old_pos, new_pos) = (positional(before), positional(after));
    if new_pos.len() < old_pos.len() && !has(after, ParamKind::VarPositional) {
        out.extend(old_pos[new_pos.len()..].iter().map(|p| p.name.clone()));
    }
    let new_keywords = keywords(after);
    if !has(after, ParamKind::VarKeyword) {
        for kw in keywords(before) {
            if !new_keywords.iter().any(|n| n.name == kw.name) {
                out.push(kw.name.clone());
            }
        }
    }
    for catch_all in [ParamKind::VarPositional, ParamKind::VarKeyword] {
        if has(before, catch_all) && !has(after, catch_all) {
            out.extend(
                before
                    .iter()
                    .filter(|p| p.param_kind == Some(catch_all))
                    .map(|p| p.name.clone()),
            );
        }
    }
    out
}

/// Names of required parameters the new side asks for that the old side did not require.
pub(crate) fn added_required(before: &[ParamRow], after: &[ParamRow]) -> Vec<String> {
    let mut out = Vec::new();
    let old_required: Vec<&ParamRow> = positional(before)
        .into_iter()
        .filter(|p| !p.optional)
        .collect();
    let new_required: Vec<&ParamRow> = positional(after)
        .into_iter()
        .filter(|p| !p.optional)
        .collect();
    if new_required.len() > old_required.len() {
        out.push(new_required[old_required.len()].name.clone());
    }
    let old_keywords = keywords(before);
    for kw in keywords(after).into_iter().filter(|p| !p.optional) {
        let was_required = old_keywords
            .iter()
            .any(|old| old.name == kw.name && !old.optional);
        if !was_required {
            out.push(kw.name.clone());
        }
    }
    out
}
