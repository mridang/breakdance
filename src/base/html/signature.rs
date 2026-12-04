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

/// The parameters of a parameter list: its top-level comma-separated parts, each trimmed, with the
/// empty parts dropped. Angle brackets nest, and an arrow's `>` closes nothing.
pub fn parameter_parts(inner: &str) -> Vec<String> {
    Brackets::with_angles(true)
        .split_top(inner, ',')
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(String::from)
        .collect()
}

/// The text inside the first `<...>` of the text, or none when there is no closed angle group.
pub fn angle_contents(name: &str) -> Option<&str> {
    let open = name.find('<')?;
    let close = Brackets::with_angles(true).matching_close(name, open)?;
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
    let scan = Brackets::with_angles(true);
    parameter_parts(inner)
        .iter()
        .map(|part| match scan.find_top(part, bound_keyword) {
            Some(at) => {
                let bounds = &part[at + bound_keyword.len()..];
                let bounds = scan
                    .split_top(bounds, bound_separator)
                    .into_iter()
                    .map(str::trim)
                    .filter(|bound| !bound.is_empty())
                    .map(String::from)
                    .collect();
                (part[..at].trim().to_string(), bounds)
            }
            None => (part.clone(), vec![]),
        })
        .collect()
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
