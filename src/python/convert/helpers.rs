//! Small helpers over dotted paths, names and quoted text.

pub(super) fn is_dunder(name: &str) -> bool {
    name.len() > 4 && name.starts_with("__") && name.ends_with("__")
}
pub(super) fn underscore_private(name: &str) -> bool {
    name.starts_with('_') && !is_dunder(name)
}
pub(super) fn last_seg(s: &str) -> &str {
    s.rsplit('.').next().unwrap_or(s)
}
pub(super) fn unquote(s: &str) -> String {
    let t = s
        .trim()
        .trim_start_matches(['r', 'b', 'f', 'R', 'B', 'F', 'u', 'U']);
    for q in ["\"\"\"", "'''", "\"", "'"] {
        if t.len() >= 2 * q.len() && t.starts_with(q) && t.ends_with(q) {
            return t[q.len()..t.len() - q.len()]
                .replace("\\n", "\n")
                .replace("\\'", "'")
                .replace("\\\"", "\"");
        }
    }
    s.trim().to_string()
}
pub(super) fn is_quoted(s: &str) -> bool {
    let t = s.trim();
    t.len() >= 2
        && (t.starts_with('\'') || t.starts_with('"'))
        && t.ends_with(t.chars().next().unwrap())
}
