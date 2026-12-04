//! The header of an impl block: its generic parameters and the rest (`Trait for Type`).

use super::text::Text;

pub(crate) struct ImplHeader {
    pub(crate) generics: String,
    pub(crate) rest: String,
}

impl ImplHeader {
    /// `impl<T> Clone for Pt<T>` gives the generics `T` and the rest `Clone for Pt<T>`.
    pub(crate) fn parse(t: &str) -> Self {
        let s = t
            .trim()
            .strip_prefix("impl")
            .unwrap_or(t.trim())
            .trim_start();
        if s.starts_with('<')
            && let Some(close) = Text(s).matching(0)
        {
            return Self {
                generics: s[1..close].to_string(),
                rest: s[close + 1..].trim().to_string(),
            };
        }
        Self {
            generics: String::new(),
            rest: s.to_string(),
        }
    }
}
