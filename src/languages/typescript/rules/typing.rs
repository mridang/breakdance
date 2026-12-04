//! A conservative assignability check over declared TypeScript type text, used by the type rules.

/// A conservative assignability check over declared type text: equal text, a literal or a union
/// whose members all fit, or a union with a member accepting the source. Anything else is not
/// assignable, so the caller keeps the finding.
pub(crate) fn assignable(src: &str, dst: &str) -> bool {
    let (src, dst) = (src.trim(), dst.trim());
    if src == dst || dst == "any" || dst == "unknown" {
        return true;
    }
    let src_members = split_union(src);
    if src_members.len() > 1 {
        return src_members.iter().all(|m| assignable(m, dst));
    }
    let dst_members = split_union(dst);
    if dst_members.len() > 1 {
        return dst_members.iter().any(|m| assignable(src, m));
    }
    literal_base(src).is_some_and(|base| base == dst)
}

/// The primitive a literal type widens to: a string, number or boolean literal.
pub(crate) fn literal_base(text: &str) -> Option<&'static str> {
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        Some("string")
    } else if text == "true" || text == "false" {
        Some("boolean")
    } else if text.parse::<f64>().is_ok() {
        Some("number")
    } else {
        None
    }
}

/// Splits a type text on its top-level `|`, leaving nested generics, tuples and object types whole.
pub(crate) fn split_union(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let mut in_string = false;
    for (i, c) in text.char_indices() {
        match c {
            '"' => in_string = !in_string,
            _ if in_string => {}
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            '|' if depth == 0 => {
                parts.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts
}

#[cfg(test)]
#[path = "typing.test.rs"]
mod tests;
