//! The label tags a TypeDoc title or member heading prints: `Static`, `Abstract`, `Internal`...

use super::element::Element;

/// The labels read from one heading or title, in the order the page prints them.
#[derive(Default, Clone)]
pub(crate) struct Labels(pub(crate) Vec<String>);

impl Labels {
    /// The label tags (`code.tsd-tag`) directly inside the element, in order.
    pub(crate) fn of(element: Element) -> Self {
        Self(
            element
                .children_named("code")
                .into_iter()
                .filter(|c| c.has_class("tsd-tag"))
                .map(|c| c.text())
                .collect(),
        )
    }

    /// The labels TypeDoc prints that become modifier words, in modifier order.
    const MODIFIERS: &'static [(&'static str, &'static str)] = &[
        ("Static", "static"),
        ("Abstract", "abstract"),
        ("Readonly", "readonly"),
        ("Optional", "optional"),
    ];

    /// The labels TypeDoc prints that become doc annotations.
    const ANNOTATIONS: &'static [(&'static str, &'static str)] = &[
        ("Internal", "@internal"),
        ("Alpha", "@alpha"),
        ("Beta", "@beta"),
    ];

    /// Whether the label is printed.
    pub(crate) fn has(&self, label: &str) -> bool {
        self.0.iter().any(|t| t == label)
    }

    /// The modifier words of the printed labels, in modifier order.
    pub(crate) fn modifiers(&self) -> Vec<String> {
        Self::MODIFIERS
            .iter()
            .filter(|(tag, _)| self.has(tag))
            .map(|(_, m)| m.to_string())
            .collect()
    }

    /// The annotations of the printed labels, in the order they are printed.
    pub(crate) fn annotations(&self) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|l| {
                Self::ANNOTATIONS
                    .iter()
                    .find(|(tag, _)| *tag == l.as_str())
                    .map(|(_, a)| a.to_string())
            })
            .collect()
    }
}
