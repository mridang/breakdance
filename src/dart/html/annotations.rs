//! The annotations and the `factory` keyword written before a declaration in its member page
//! source.

/// Annotations written before a declaration in its source, without the `@` and with their
/// arguments (`Deprecated('use x')`), plus whether it is a `factory`.
pub(super) fn leading_annotations(src: &str) -> (Vec<String>, bool) {
    let mut rest = src.trim_start();
    let mut anns = vec![];
    while let Some(after_at) = rest.strip_prefix('@') {
        let name_end = after_at
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
            .unwrap_or(after_at.len());
        let mut ann = after_at[..name_end].to_string();
        rest = after_at[name_end..].trim_start();
        if rest.starts_with('(') {
            let mut depth = 0usize;
            let mut end = rest.len();
            for (i, c) in rest.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            ann.push_str(&rest[..end]);
            rest = rest[end..].trim_start();
        }
        if !ann.is_empty() {
            anns.push(ann);
        }
    }
    let factory = rest.split_whitespace().next() == Some("factory");
    (anns, factory)
}
