//! The header of a declaration page: the text of its description, and the modifier badges of its
//! heading.

use super::decl_page::DeclPage;

impl<'a> DeclPage<'a> {
    const DESCRIPTION: &'static str = "section.desc";
    const PARAGRAPHS: &'static str = "p, pre";
    const FEATURE: &'static str = "h1 a.feature";

    /// The text of the description paragraphs, one per paragraph, when there are any.
    pub(super) fn docs(&self) -> Option<String> {
        let docs: Vec<String> = self
            .node()
            .select(Self::DESCRIPTION)
            .iter()
            .flat_map(|d| d.select(Self::PARAGRAPHS).into_iter().map(|p| p.text()))
            .map(|p| p.trim().to_string())
            .collect();
        (!docs.is_empty()).then(|| docs.join("\n\n"))
    }

    /// The modifier badges of the heading, named as the entry reads them.
    pub(super) fn modifiers(&self) -> Vec<String> {
        self.node()
            .select(Self::FEATURE)
            .into_iter()
            .filter_map(|f| match f.read().as_str() {
                "abstract" | "interface" | "base" | "final" | "sealed" => Some(f.read()),
                "mixin" => Some("mixinClass".to_string()),
                _ => None,
            })
            .collect()
    }
}
