//! The canonical path of a DocC page: the breadcrumb, then the symbol's own name.

/// The path components of a page, the module first and the symbol's own name last.
#[derive(Clone, Default)]
pub(super) struct DocPath(Vec<String>);

impl DocPath {
    /// The canonical path. A member's title carries its container (`Mode.fast`), so that prefix is
    /// removed from the name.
    pub(super) fn canonical(ancestors: Vec<String>, title: String) -> Self {
        let containers = ancestors.iter().skip(1).cloned().collect::<Vec<_>>();
        let own = [
            containers.join("."),
            containers.last().cloned().unwrap_or_default(),
        ]
        .iter()
        .filter(|p| !p.is_empty())
        .find_map(|p| title.strip_prefix(&format!("{p}.")))
        .map(str::to_string)
        .unwrap_or(title);
        let mut path = ancestors;
        path.push(own);
        Self(path)
    }

    /// Whether the page sits below the module, which is what a parent-less symbol never does.
    pub(super) fn is_nested(&self) -> bool {
        self.0.len() > 1
    }

    /// The symbol's own name, which may itself hold dots (an operator).
    pub(super) fn name(&self) -> &str {
        self.0.last().map(String::as_str).unwrap_or_default()
    }

    /// The dotted path.
    pub(super) fn dotted(&self) -> String {
        self.0.join(".")
    }

    /// The components of the dotted path. The name is kept whole, so an operator with dots stays
    /// one component.
    pub(super) fn components(&self) -> Vec<String> {
        let dotted = self.dotted();
        let prefix = dotted.strip_suffix(self.name()).unwrap_or_default();
        let mut parts: Vec<String> = prefix
            .trim_end_matches('.')
            .split('.')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
        parts.push(self.name().to_string());
        parts
    }

    /// The `/`-separated key of the page, which stands in for a USR.
    pub(super) fn key(&self) -> String {
        self.components().join("/")
    }
}

#[cfg(test)]
#[path = "doc_path.test.rs"]
mod tests;
