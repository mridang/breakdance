//! Builds member names and parameter ids from uids.

/// Member name from its uid: the part after the owner, without the parameter list or the
/// generic arity, with constructors as `.ctor`.
pub(crate) fn member_name(uid: &str, owner: &str) -> String {
    let rest = uid
        .strip_prefix(owner)
        .and_then(|r| r.strip_prefix('.'))
        .unwrap_or(uid);
    let head = rest.split('(').next().unwrap_or(rest);
    match head {
        "#ctor" => ".ctor".into(),
        other => other.split('`').next().unwrap_or(other).to_string(),
    }
}

pub(crate) fn param_id(modifier: &Option<String>, ty: &str) -> String {
    match modifier.as_deref() {
        Some(m @ ("ref" | "out" | "in")) => format!("{m} {ty}"),
        _ => ty.to_string(),
    }
}
