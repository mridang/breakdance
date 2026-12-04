//! The labels above the first member of a class page: `Abstract yes` and `Final yes`.

use super::article::Article;
use super::element::Element;

/// Whether the class is abstract and whether it is final, read from the labels above its first
/// member.
pub(crate) struct ClassLabels {
    pub(crate) is_abstract: bool,
    pub(crate) is_final: bool,
}

impl ClassLabels {
    const LABELS: &'static str = "article, div.phpdocumentor-label";

    /// Reads the labels of the page in document order, stopping at the first member article.
    pub(crate) fn read(root: &Element) -> Self {
        let mut labels = ClassLabels {
            is_abstract: false,
            is_final: false,
        };
        for node in root.all(Self::LABELS) {
            if node.tag() == "article" && Article::new(node).member_kind().is_some() {
                break;
            }
            if node.tag() == "div" {
                let flat: String = node
                    .text()
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
                    .to_lowercase();
                labels.is_abstract |= flat.contains("abstractyes");
                labels.is_final |= flat.contains("finalyes");
            }
        }
        labels
    }
}
