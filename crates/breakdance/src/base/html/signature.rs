//! Text helpers for C-family signatures: leading annotations, parameter lists, the contents of an
//! angle-bracket group and generic type parameters. Each is read with the shared bracket scanner.

use super::scan::Brackets;

/// Splits the annotations that lead a signature off its text. An annotation starts with one of the
/// prefixes, the longest matching one winning. When the prefix ends in an opening bracket (`#[`,
/// `[`) the annotation runs to the matching close; otherwise a name follows the prefix, and an
/// argument list in round brackets may follow the name. Returns each annotation with its prefix, in
/// order, and the rest of the text with its leading whitespace removed.
pub fn leading_annotations<'a>(text: &'a str, prefixes: &[&str]) -> (Vec<String>, &'a str) {
    let rest = text.trim_start();
    match annotation_end(rest, prefixes) {
        Some(end) => {
            let (more, tail) = leading_annotations(&rest[end..], prefixes);
            (
                std::iter::once(rest[..end].to_string())
                    .chain(more)
                    .collect(),
                tail,
            )
        }
        None => (vec![], rest),
    }
}

/// The byte offset just past the annotation that starts the text, when one does.
fn annotation_end(text: &str, prefixes: &[&str]) -> Option<usize> {
    let prefix = prefixes
        .iter()
        .filter(|p| !p.is_empty() && text.starts_with(**p))
        .max_by_key(|p| p.len())?;
    if prefix.ends_with(['(', '[', '{']) {
        return Brackets::default()
            .matching_close(text, prefix.len() - 1)
            .map(|close| close + 1);
    }
    let name_end = text[prefix.len()..]
        .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '.' | ':')))
        .map_or(text.len(), |i| prefix.len() + i);
    if name_end == prefix.len() {
        None
    } else if text[name_end..].starts_with('(') {
        Brackets::default()
            .matching_close(text, name_end)
            .map(|close| close + 1)
    } else {
        Some(name_end)
    }
}

/// The brackets the helpers read with when they are given no rules: angle brackets count, and the
/// `>` of a `->` or `=>` arrow closes nothing.
const ANGLES: Brackets = Brackets::with_angles(&["->", "=>"]);

/// The parameters of a parameter list: its top-level comma-separated parts, each trimmed, with the
/// empty parts dropped. Angle brackets nest, and an arrow's `>` closes nothing.
pub fn parameter_parts(inner: &str) -> Vec<String> {
    parameter_parts_with(inner, ANGLES)
}

/// The parameters of a parameter list, split by `rules`: its top-level comma-separated parts, each
/// trimmed, with the empty parts dropped.
pub fn parameter_parts_with(inner: &str, rules: Brackets) -> Vec<String> {
    rules.split_trimmed(inner, ',', false)
}

/// The text inside the first `<...>` of the text, or none when there is no closed angle group.
pub fn angle_contents(name: &str) -> Option<&str> {
    angle_contents_with(name, ANGLES)
}

/// The text inside the first `<...>` of the text, with the angle group found by `rules`, or none
/// when there is no closed angle group.
pub fn angle_contents_with(name: &str, rules: Brackets) -> Option<&str> {
    let open = name.find('<')?;
    let close = rules.matching_close(name, open)?;
    Some(&name[open + 1..close])
}

/// The type parameters of a generic list, each with its bounds. A parameter's bounds follow the
/// first top-level `bound_keyword` (`extends`, or `:` in Rust) and are split at `bound_separator`
/// (`&` for Java, `+` for Rust). A parameter without the keyword has no bounds.
pub fn type_parameters(
    inner: &str,
    bound_keyword: &str,
    bound_separator: char,
) -> Vec<(String, Vec<String>)> {
    type_parameters_with(inner, bound_keyword, bound_separator, ANGLES)
}

/// The type parameters of a generic list, read with `rules`. Each parameter's bounds follow its
/// first top-level `bound_keyword` and are split at `bound_separator`; a parameter without the
/// keyword has no bounds.
pub fn type_parameters_with(
    inner: &str,
    bound_keyword: &str,
    bound_separator: char,
    rules: Brackets,
) -> Vec<(String, Vec<String>)> {
    parameter_parts_with(inner, rules)
        .iter()
        .map(|part| match rules.find_top(part, bound_keyword) {
            Some(at) => {
                let bounds = &part[at + bound_keyword.len()..];
                let bounds = rules.split_trimmed(bounds, bound_separator, false);
                (part[..at].trim().to_string(), bounds)
            }
            None => (part.clone(), vec![]),
        })
        .collect()
}

/// The text with every top-level `<...>` group removed, with the groups found by `rules`. An
/// angle bracket that is never closed removes nothing, and the text from it on is kept.
pub fn strip_angles(text: &str, rules: Brackets) -> String {
    match rules.find_top(text, "<") {
        Some(open) => match rules.matching_close(text, open) {
            Some(close) => format!(
                "{}{}",
                &text[..open],
                strip_angles(&text[close + 1..], rules)
            ),
            None => text.to_string(),
        },
        None => text.to_string(),
    }
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
