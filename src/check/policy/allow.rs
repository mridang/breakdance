//! Allow-list matching for external types, and the TOML hint that would allow one.

use super::Policy;
use super::glob::glob_match;

const SEPARATORS: &[char] = &['.', '\\', '/', ':', '#'];

impl Policy {
    /// True when `allow_external` accepts the type (its id or text, or a package prefix of them).
    pub fn allows(&self, id: Option<&str>, text: &str) -> bool {
        self.section
            .allow_external
            .iter()
            .any(|glob| candidates(id, text).iter().any(|c| glob_match(glob, c)))
    }

    /// A TOML-ready `allow_external` entry that would accept the type: its package glob.
    pub fn allow_hint(id: Option<&str>, text: &str) -> String {
        let base = clean(id.unwrap_or(text));
        let glob = match base.rfind(SEPARATORS) {
            Some(i) => format!("{}*", &base[..=i]),
            None => base,
        };
        format!("allow_external = [\"{}\"]", glob.replace('\\', "\\\\"))
    }
}

/// Strips modifiers that are not part of the name: generics, pointers, references, nullability,
/// array brackets and a leading namespace separator.
fn clean(s: &str) -> String {
    let s = s.split('<').next().unwrap_or(s);
    s.trim_matches(|c: char| matches!(c, '*' | '&' | '?' | '[' | ']' | ' '))
        .trim_start_matches('\\')
        .to_string()
}

fn candidates(id: Option<&str>, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in id.into_iter().chain(std::iter::once(text)) {
        out.push(raw.to_string());
        let c = clean(raw);
        for (i, ch) in c.char_indices() {
            if SEPARATORS.contains(&ch) {
                out.push(c[..i].to_string());
            }
        }
        out.push(c);
    }
    out
}
