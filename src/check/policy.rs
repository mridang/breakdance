//! The user policy (TOML) and the per-language defaults that sit under it.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    policy: Section,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Section {
    /// Globs (`*` matches any run of characters) for external types that may be exposed.
    #[serde(default)]
    allow_external: Vec<String>,
    /// A non-empty list switches on explicit mode: only marked symbols are public API.
    #[serde(default)]
    public_api_markers: Vec<String>,
    /// Extends the per-language defaults.
    #[serde(default)]
    internal_markers: Vec<String>,
    /// Set to false to drop the per-language defaults and use `internal_markers` alone.
    #[serde(default = "yes")]
    default_internal_markers: bool,
}

fn yes() -> bool {
    true
}

impl Default for Section {
    fn default() -> Self {
        Section {
            allow_external: vec![],
            public_api_markers: vec![],
            internal_markers: vec![],
            default_internal_markers: true,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Policy {
    section: Section,
}

/// How a symbol is recognised as internal: text found in annotations or at the start of a docs
/// line, or a substring of its id (Go's `/internal/` package rule).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InternalRules {
    pub text_markers: Vec<String>,
    pub id_markers: Vec<String>,
}

const SEPARATORS: &[char] = &['.', '\\', '/', ':', '#'];

impl Policy {
    pub fn parse(text: &str) -> Result<Policy> {
        let file: File = toml::from_str(text).map_err(|e| anyhow::anyhow!("{}", e.message()))?;
        Ok(Policy {
            section: file.policy,
        })
    }

    pub fn load(path: &Path) -> Result<Policy> {
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Policy::parse(&text).with_context(|| format!("policy {}", path.display()))
    }

    /// Explicit mode: the public API is the marked symbols only.
    pub fn explicit(&self) -> bool {
        !self.section.public_api_markers.is_empty()
    }

    pub fn public_api_markers(&self) -> &[String] {
        &self.section.public_api_markers
    }

    pub fn internal_rules(&self, language: &str) -> InternalRules {
        let mut rules = InternalRules::default();
        if self.section.default_internal_markers {
            let (text, ids): (&[&str], &[&str]) = match language {
                "php" | "java" | "typescript" | "dart" => (&["@internal"], &[]),
                "ruby" => (&["@internal", "@api private"], &[]),
                "rust" => (&["doc(hidden)"], &[]),
                "go" => (&[], &["/internal/"]),
                _ => (&[], &[]),
            };
            rules.text_markers = text.iter().map(|s| s.to_string()).collect();
            rules.id_markers = ids.iter().map(|s| s.to_string()).collect();
        }
        rules
            .text_markers
            .extend(self.section.internal_markers.iter().cloned());
        rules
    }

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

/// Whole-string glob match where `*` matches any run of characters (including none).
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == text;
    }
    let first = parts[0];
    let last = parts[parts.len() - 1];
    if !text.starts_with(first) || text.len() < first.len() + last.len() || !text.ends_with(last) {
        return false;
    }
    let mut rest = &text[first.len()..text.len() - last.len()];
    for mid in &parts[1..parts.len() - 1] {
        match rest.find(mid) {
            Some(i) => rest = &rest[i + mid.len()..],
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_documented_example() {
        let p = Policy::parse(
            "[policy]\nallow_external = [\"Psr\\\\Http\\\\Message\\\\*\", \"java.*\", \"dep::Headers\"]\n\
             public_api_markers = []\ninternal_markers = []\n",
        )
        .unwrap();
        assert!(!p.explicit());
        assert!(p.allows(None, "Psr\\Http\\Message\\ResponseInterface"));
        assert!(p.allows(Some("java.util.List"), "List<String>"));
        assert!(p.allows(None, "dep::Headers"));
        assert!(!p.allows(None, "dep::Other"));
    }

    #[test]
    fn empty_policy_allows_nothing_and_is_default_mode() {
        let p = Policy::parse("").unwrap();
        assert!(!p.explicit());
        assert!(!p.allows(None, "dep.Headers"));
    }

    #[test]
    fn markers_enable_explicit_mode() {
        let p = Policy::parse("[policy]\npublic_api_markers = [\"@api\"]").unwrap();
        assert!(p.explicit());
        assert_eq!(p.public_api_markers(), ["@api"]);
    }

    #[test]
    fn unknown_keys_are_errors_with_the_key_named() {
        let top = Policy::parse("[polcy]\nallow_external = []")
            .unwrap_err()
            .to_string();
        assert!(top.contains("polcy"), "{top}");
        let inner = Policy::parse("[policy]\nallow_extern = []")
            .unwrap_err()
            .to_string();
        assert!(inner.contains("allow_extern"), "{inner}");
    }

    #[test]
    fn wrong_types_and_bad_toml_are_errors() {
        assert!(Policy::parse("[policy]\nallow_external = \"dep.*\"").is_err());
        assert!(Policy::parse("[policy").is_err());
    }

    #[test]
    fn language_defaults_extend_and_can_be_dropped() {
        let none = Policy::parse("").unwrap();
        assert_eq!(
            none.internal_rules("ruby").text_markers,
            ["@internal", "@api private"]
        );
        assert_eq!(none.internal_rules("rust").text_markers, ["doc(hidden)"]);
        assert_eq!(none.internal_rules("go").id_markers, ["/internal/"]);
        assert!(none.internal_rules("python").text_markers.is_empty());
        let extended = Policy::parse("[policy]\ninternal_markers = [\"@private\"]").unwrap();
        assert_eq!(
            extended.internal_rules("php").text_markers,
            ["@internal", "@private"]
        );
        let only = Policy::parse(
            "[policy]\ndefault_internal_markers = false\ninternal_markers = [\"@x\"]",
        )
        .unwrap();
        assert_eq!(only.internal_rules("php").text_markers, ["@x"]);
    }

    #[test]
    fn globs_match_whole_strings_with_wildcards() {
        assert!(glob_match("a*c", "abc"));
        assert!(glob_match("a*c", "ac"));
        assert!(glob_match("*", ""));
        assert!(glob_match("a*b*c", "aXbYc"));
        assert!(!glob_match("a*c", "abd"));
        assert!(!glob_match("abc", "abcd"));
    }

    #[test]
    fn package_prefixes_and_decorations_are_matched() {
        let p = Policy::parse("[policy]\nallow_external = [\"google.golang.org/grpc\", \"dep.*\"]")
            .unwrap();
        assert!(p.allows(
            Some("google.golang.org/grpc.ClientConn"),
            "*grpc.ClientConn"
        ));
        assert!(p.allows(None, "*dep.Headers"));
        assert!(p.allows(None, "dep.List<X>"));
    }

    #[test]
    fn hints_are_toml_ready_package_globs() {
        assert_eq!(
            Policy::allow_hint(None, "dep::Headers"),
            "allow_external = [\"dep::*\"]"
        );
        assert_eq!(
            Policy::allow_hint(None, "Psr\\Http\\Message\\ResponseInterface"),
            "allow_external = [\"Psr\\\\Http\\\\Message\\\\*\"]"
        );
        assert_eq!(
            Policy::allow_hint(None, "Headers"),
            "allow_external = [\"Headers\"]"
        );
    }
}
