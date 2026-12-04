//! Merges the getter and setter of one member into a single property entry.

use super::*;

/// One property for the member's `get` and `set` signatures. Its type is the getter's return type,
/// or the setter's parameter type; without a setter it is readonly. Its doc comment, location and
/// notes come from the getter, else the setter.
pub(crate) fn accessor(
    name: &str,
    base: String,
    entries: Vec<SigEntry>,
    parent: Option<String>,
    (visibility, mut modifiers): (Visibility, Vec<String>),
) -> Option<Entry<TsSig>> {
    let find = |k: &str| entries.iter().position(|s| s.kind.as_deref() == Some(k));
    let (get, set) = (find(K_GET), find(K_SET));
    let ty = get
        .and_then(|i| entries[i].sig.ty.clone())
        .or_else(|| set.and_then(|i| entries[i].sig.params.as_ref()?.first()?.ty.clone()));
    let accessor = match (get.is_some(), set.is_some()) {
        (true, true) => "get/set",
        (true, false) => "get",
        _ => "set",
    };
    if set.is_none() && !modifiers.iter().any(|m| m == "readonly") {
        modifiers.push("readonly".into());
    }
    let mut src = entries.into_iter().nth(get.or(set)?)?;
    src.sig = HtmlSig {
        ty,
        ..Default::default()
    };
    let mut e = sig_object("property", name, base, src);
    place(&mut e, parent, visibility, modifiers);
    e.extra.insert("accessor".into(), json!(accessor));
    Some(e)
}
