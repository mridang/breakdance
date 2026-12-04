//! The tail of a callable declaration: `async`, `throws`, `rethrows` and the return type.

use super::callable::Tail;
use super::text::{find_top, norm};
use super::types::make_type;
use crate::model::TypeRef;
use std::collections::{BTreeMap, BTreeSet};

/// The tail of a declaration with nothing after its parameters.
pub(super) fn empty_tail() -> Tail {
    Tail {
        is_async: false,
        rethrows: false,
        throws: vec![],
        returns: None,
    }
}

/// Reads `[async] [throws|rethrows[(T)]] [-> R] [where ...]`, the text after the parameter list.
pub(super) fn parse_tail(
    after: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Tail {
    let (pre, ret_part) = match find_top(after, "->") {
        Some(p) => (&after[..p], Some(after[p + 2..].trim())),
        None => (after, None),
    };
    let pre_nowhere = match find_top(pre, "where ") {
        Some(p) => &pre[..p],
        None => pre,
    };
    let mut tail = empty_tail();
    tail.is_async = pre_nowhere
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "async");
    for kw in ["rethrows", "throws"] {
        if let Some(p) = pre_nowhere.find(kw) {
            if kw == "rethrows" {
                tail.rethrows = true;
            }
            let after_kw = pre_nowhere[p + kw.len()..].trim_start();
            if let Some(inner) = after_kw.strip_prefix('(')
                && let Some(e) = inner.find(')')
            {
                tail.throws
                    .push(make_type(inner[..e].trim(), lookup, ids, own));
            } else {
                tail.throws.push(TypeRef::text("any Error"));
            }
            break;
        }
    }
    if let Some(r) = ret_part {
        let r = match find_top(r, " where ") {
            Some(p) => &r[..p],
            None => r,
        };
        let r = norm(r);
        if !r.is_empty() {
            tail.returns = Some(make_type(&r, lookup, ids, own));
        }
    }
    tail
}
