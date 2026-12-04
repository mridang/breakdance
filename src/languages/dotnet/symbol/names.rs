//! Strips generic arity from uids and works out effective visibility.

use crate::languages::dotnet::raw::node::Node;
use crate::languages::dotnet::text::brackets::skip_attrs;
use crate::languages::dotnet::text::csharp::content_csharp;
use crate::languages::dotnet::text::leading::leading;
use crate::languages::dotnet::text::visibility::{rank, vis_of};
use crate::model::*;
use std::collections::BTreeMap;

/// Last segment of a type uid, without its arity; nested types lose their owner's prefix.
pub(crate) fn strip_arity(uid: &str, parent: Option<&str>) -> String {
    let own = match parent {
        Some(p) => uid
            .strip_prefix(p)
            .and_then(|r| r.strip_prefix('.'))
            .unwrap_or(uid),
        None => uid.rsplit('.').next().unwrap_or(uid),
    };
    own.split('`').next().unwrap_or(own).to_string()
}

/// Effective visibility of a type: its own, capped by every enclosing type's.
pub(crate) fn effective_vis(
    by_uid: &BTreeMap<&str, &Node>,
    uid: Option<&str>,
    depth: usize,
) -> Visibility {
    let Some(n) = uid.and_then(|u| by_uid.get(u)) else {
        return Visibility::Public;
    };
    let parent = n.parent.as_deref().filter(|p| by_uid.contains_key(p));
    let (vis, _, _) = leading(skip_attrs(content_csharp(&n.syntax)));
    let own = match vis {
        Some(v) => vis_of(&v),
        None if parent.is_none() => Visibility::Internal,
        None => Visibility::Private,
    };
    if depth >= 32 || parent.is_none() {
        return own;
    }
    let up = effective_vis(by_uid, parent, depth + 1);
    if rank(up) < rank(own) { up } else { own }
}
