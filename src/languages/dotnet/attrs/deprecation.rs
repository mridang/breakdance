//! Maps Obsolete and EditorBrowsable attributes to deprecation and internal flags.

use crate::languages::dotnet::raw::attrs::RawAttr;
use crate::model::*;

pub(crate) fn deprecation(attrs: &[RawAttr]) -> Option<Deprecation> {
    let a = attrs.iter().find(|a| a.ty.ends_with("ObsoleteAttribute"))?;
    let message = a
        .arguments
        .first()
        .map(|x| x.value.clone())
        .filter(|m| !m.is_empty());
    let for_removal = a
        .arguments
        .get(1)
        .is_some_and(|x| x.value.eq_ignore_ascii_case("true"));
    Some(Deprecation {
        message,
        since: None,
        for_removal,
    })
}

pub(crate) fn hidden_from_editor(attrs: &[RawAttr]) -> bool {
    attrs.iter().any(|a| {
        a.ty.ends_with("EditorBrowsableAttribute")
            && a.arguments
                .first()
                .is_some_and(|x| matches!(x.value.as_str(), "1" | "Never"))
    })
}
