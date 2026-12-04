//! Type references: the names a declaration uses, resolved to an origin and a target where
//! possible.

use super::origin::classify;
use super::text::{find_top, norm, split_top};
use crate::model::{Origin, TypeRef};
use std::collections::{BTreeMap, BTreeSet};

/// Value in a [`lookup`] map that marks a generic parameter in scope rather than a USR.
pub(crate) const TYPE_PARAM: &str = "<type-param>";

/// Builds the type reference of a written type: optional and collection forms are unwrapped into
/// their arguments, and the base name is resolved through `lookup`.
pub(crate) fn make_type(
    text: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> TypeRef {
    let text = norm(text);
    let mut core = text.as_str();
    let mut nullable = false;
    if let Some(c) = core.strip_suffix('?').or_else(|| core.strip_suffix('!')) {
        core = c.trim();
        nullable = true;
    }
    let mut tr = TypeRef::text(text.clone());
    let mut args = Vec::new();
    let mut base = core.to_string();
    if let Some(inner) = core.strip_prefix('[').and_then(|c| c.strip_suffix(']')) {
        base.clear();
        tr.origin = Origin::Builtin;
        match find_top(inner, " : ") {
            Some(p) => {
                args.push(make_type(&inner[..p], lookup, ids, own));
                args.push(make_type(&inner[p + 3..], lookup, ids, own));
            }
            None => args.push(make_type(inner, lookup, ids, own)),
        }
    } else if core.ends_with('>')
        && let Some(lt) = core.find('<')
    {
        base = core[..lt].to_string();
        for a in split_top(&core[lt + 1..core.len() - 1], ',') {
            args.push(make_type(&a, lookup, ids, own));
        }
        if base == "Optional" {
            nullable = true;
        }
    }
    let name = base
        .trim_start_matches("any ")
        .trim_start_matches("some ")
        .trim_start_matches("inout ")
        .trim();
    if !name.is_empty()
        && let Some(usr) = lookup.get(name)
    {
        if usr == TYPE_PARAM {
            tr.origin = Origin::TypeParam;
        } else {
            tr.origin = classify(usr, own);
            tr.target = ids.get(usr).cloned();
        }
    } else if matches!(name, "Any" | "AnyObject") {
        tr.origin = Origin::Builtin;
    }
    tr.args = args;
    tr.nullable = Some(nullable);
    tr
}
