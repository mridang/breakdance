//! The documentation of a page or a signature: the text and deprecation of its comment blocks,
//! the labels printed with it, and the location and relation notes its sources state.

use crate::base::html::spec::Values;
use crate::base::html::{Node, blob_location};
use crate::model::{Deprecation, Location};

/// What a source text starts with when its path was read from a source link, in place of
/// `Defined in `.
const LINKED: &str = "Linked in ";

/// The doc comment of a page or a signature: its text, deprecation, labels and sources.
#[derive(Clone, Copy)]
pub(crate) struct Doc<'a> {
    /// The values the comment blocks and sources were read into.
    values: &'a Values,
    /// The labels printed with the declaration.
    labels: Labels<'a>,
}

impl<'a> Doc<'a> {
    /// The relation notes a sources aside may state, with the `ext` key each one is stored under.
    const RELATIONS: [(&'static str, &'static str); 3] = [
        ("Inherited from ", "inherited_from"),
        ("Overrides ", "overwrites"),
        ("Implementation of ", "implementation_of"),
    ];

    /// The doc comment read into `values`, printed with `labels`.
    pub(crate) fn new(values: &'a Values, labels: Labels<'a>) -> Self {
        Self { values, labels }
    }

    /// The text of each child of a comment block that is not a tag block.
    pub(crate) fn parts(block: Node<'_>) -> Vec<String> {
        let children = block.children().into_iter();
        let text = children
            .filter(|c| !c.has_class_prefix("tsd-tag"))
            .map(|c| c.text());
        text.filter(|t| !t.is_empty()).collect()
    }

    /// The message of a block's last `@deprecated` tag, empty when it gives none.
    pub(crate) fn deprecation(block: Node<'_>) -> Option<String> {
        let tags = block.children().into_iter();
        let tag = tags.filter(|c| c.has_class("tsd-tag-deprecated")).last()?;
        Some(tag.first("p").map(|p| p.text()).unwrap_or_default())
    }

    /// The comment's text: the paragraphs of its blocks joined by blank lines.
    pub(crate) fn text(&self) -> Option<String> {
        let parts = self.values.list("docs");
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }

    /// The deprecation of the last block that carries one.
    pub(crate) fn deprecated(&self) -> Option<Deprecation> {
        let message = self.values.list("deprecated").last()?;
        Some(Deprecation {
            message: (!message.is_empty()).then(|| message.clone()),
            since: None,
            for_removal: false,
        })
    }

    /// The annotations the labels give.
    pub(crate) fn annotations(&self) -> Vec<String> {
        self.labels.annotations()
    }

    /// Whether the labels mark the declaration `@internal`.
    pub(crate) fn internal(&self) -> bool {
        self.labels.has("Internal")
    }

    /// The text of a sources item. A `Defined in` item that links into a forge gives the path and
    /// line of the link, since TypeDoc writes its text relative to the `basePath` of the run.
    pub(crate) fn source(item: Node<'_>) -> Option<String> {
        let text = item.text();
        let linked = text.starts_with("Defined in ").then(|| {
            let location = blob_location(item.first("a")?.attr("href")?)?;
            Some(format!("{LINKED}{}:{}", location.file, location.line?))
        });
        Some(linked.flatten().unwrap_or(text))
    }

    /// The first `Defined in file:line` the sources state.
    pub(crate) fn location(&self) -> Option<Location> {
        let sources = self.values.list("sources");
        sources.iter().find_map(|text| Self::location_of(text))
    }

    /// The place one source text names.
    pub(crate) fn location_of(text: &str) -> Option<Location> {
        let linked = text.strip_prefix(LINKED);
        let stated = linked.or_else(|| text.strip_prefix("Defined in "))?;
        let (file, line) = stated.rsplit_once(':')?;
        let line = line.trim().parse().ok()?;
        let file = file.trim().replace('\\', "/");
        Some(Location {
            file,
            line: Some(line),
            linked: linked.is_some(),
        })
    }

    /// The label the last note of each relation names, with the relation's `ext` key.
    pub(crate) fn notes(&self) -> Vec<(&'static str, &'a str)> {
        let notes = self.values.list("sources");
        let last = |prefix| notes.iter().rev().find_map(|n| n.strip_prefix(prefix));
        let found = Self::RELATIONS
            .iter()
            .filter_map(|(prefix, key)| Some((*key, last(*prefix)?)));
        found
            .map(|(key, label)| (key, label.trim_end_matches('.')))
            .collect()
    }
}

/// The label tags printed with a title, a member heading or a signature.
#[derive(Clone, Copy)]
pub(crate) struct Labels<'a>(pub(crate) &'a [String]);

impl Labels<'_> {
    /// The labels that become modifier words, in modifier order.
    const MODIFIERS: [(&'static str, &'static str); 4] = [
        ("Static", "static"),
        ("Abstract", "abstract"),
        ("Readonly", "readonly"),
        ("Optional", "optional"),
    ];

    /// The labels that become annotations.
    const ANNOTATIONS: [(&'static str, &'static str); 3] = [
        ("Internal", "@internal"),
        ("Alpha", "@alpha"),
        ("Beta", "@beta"),
    ];

    /// Whether the label is printed.
    pub(crate) fn has(&self, label: &str) -> bool {
        self.0.iter().any(|l| l == label)
    }

    /// The modifier words of the printed labels, in modifier order.
    pub(crate) fn modifiers(&self) -> Vec<String> {
        let printed = Self::MODIFIERS.iter().filter(|(label, _)| self.has(label));
        printed.map(|(_, word)| word.to_string()).collect()
    }

    /// The annotations of the printed labels, each once, in the order they are first printed.
    fn annotations(&self) -> Vec<String> {
        let labels = self.0.iter().enumerate();
        let firsts = labels.filter(|(at, l)| !self.0[..*at].contains(l));
        let found = firsts.filter_map(|(_, l)| Self::ANNOTATIONS.iter().find(|(tag, _)| tag == l));
        found.map(|(_, a)| a.to_string()).collect()
    }
}

#[cfg(test)]
#[path = "doc.test.rs"]
mod tests;
