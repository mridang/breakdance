//! An attribute as the source page writes it, such as `unsafe(export_name = "f")` or
//! `target_feature(enable = "avx2")`, read into the facts the Rust rules compare.

use super::decl::Text;

/// One attribute, given without its `#[` and `]`.
pub(crate) struct Attribute<'a>(&'a str);

impl<'a> Attribute<'a> {
    /// The attribute with the text of one `#[...]` in source.
    pub(crate) fn of(text: &'a str) -> Self {
        Self(text)
    }

    /// The attribute without its `unsafe(...)` wrapper, such as `export_name = "f"`.
    pub(crate) fn inner(&self) -> &'a str {
        self.0
            .strip_prefix("unsafe(")
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or(self.0)
            .trim()
    }

    /// The name of the attribute, before its arguments or its value.
    pub(crate) fn name(&self) -> &'a str {
        let inner = self.inner();
        let end = inner.find(['(', '=']).unwrap_or(inner.len());
        inner[..end].trim()
    }

    /// The text inside the parentheses after the name, split at its top-level commas.
    pub(crate) fn arguments(&self) -> Vec<String> {
        let inner = self.inner();
        match inner.find('(') {
            Some(open) => {
                let body = inner[open + 1..]
                    .strip_suffix(')')
                    .unwrap_or(&inner[open + 1..]);
                Text(body).split(',')
            }
            None => Vec::new(),
        }
    }

    /// The value after `=`, without its quotes, when the attribute has one.
    pub(crate) fn value(&self) -> Option<String> {
        let (_, value) = self.inner().split_once('=')?;
        Some(value.trim().trim_matches('"').to_string())
    }

    /// The features a `target_feature` attribute enables, such as `avx2`.
    pub(crate) fn features(&self) -> Vec<String> {
        if self.name() != "target_feature" {
            return Vec::new();
        }
        self.arguments()
            .iter()
            .filter_map(|argument| {
                let (key, value) = argument.split_once('=')?;
                (key.trim() == "enable").then(|| value.trim().trim_matches('"').to_string())
            })
            .collect()
    }

    /// The helper attributes a `proc_macro_derive` attribute declares, such as `helper`.
    pub(crate) fn helpers(&self) -> Vec<String> {
        if self.name() != "proc_macro_derive" {
            return Vec::new();
        }
        self.arguments()
            .iter()
            .filter_map(|argument| {
                let body = argument.strip_prefix("attributes(")?.strip_suffix(')')?;
                Some(Text(body).split(','))
            })
            .flatten()
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "attribute.test.rs"]
mod tests;
