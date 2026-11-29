//! Reads C# access keywords and ranks visibility levels.

use crate::model::*;

pub(crate) fn vis_of(s: &str) -> Visibility {
    match s {
        "public" => Visibility::Public,
        "protected" | "protected internal" => Visibility::Protected,
        "internal" => Visibility::Internal,
        "private" | "private protected" => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

pub(crate) fn rank(v: Visibility) -> u8 {
    match v {
        Visibility::Public => 3,
        Visibility::Protected => 2,
        Visibility::Internal => 1,
        _ => 0,
    }
}
