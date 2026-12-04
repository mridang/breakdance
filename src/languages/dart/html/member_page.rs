//! A member's own page: it names the owner the member belongs to, and declares the member's source.

use super::heading::Heading;
use super::node::Node;
use super::source_text::SourceText;
use crate::base::html::Entry;
use crate::languages::dart::package::{DeclSource, Kind, Sig};

/// The page of one member. `owner` is the class, mixin, enum or extension the member belongs to,
/// or the library for a top-level member.
pub(crate) struct MemberPage {
    owner: String,
    name: String,
    source: String,
}

impl MemberPage {
    /// Reads the member page of a heading: its owner is named in the description, its name is the
    /// heading without its owner, and its source is the first code block of the page.
    pub(crate) fn read(main: Node<'_>, desc: &str, library: &str, heading: &Heading<'_>) -> Self {
        let owner = desc
            .split(" from Class ")
            .nth(1)
            .or_else(|| desc.split(" from the ").nth(1))
            .and_then(|r| r.split_whitespace().next())
            .unwrap_or(library)
            .to_string();
        let name = heading.name();
        let name = name
            .strip_prefix("operator ")
            .map(str::to_string)
            .unwrap_or_else(|| name.rsplit('.').next().unwrap_or("").to_string());
        let source = main.first("pre").map(|p| p.text()).unwrap_or_default();
        Self {
            owner,
            name,
            source,
        }
    }

    /// The source the page declares, as the shared entry the dialect files.
    pub(crate) fn entry(&self) -> Entry<Sig> {
        let (annotations, factory) = SourceText::new(&self.source).leading_annotations();
        let mut e = Kind::Member.entry(&self.name);
        e.sig.source = Some(DeclSource {
            owner: self.owner.clone(),
            annotations,
            factory,
        });
        e
    }

    /// The declared source of the member, as the context keeps it by owner and name.
    pub(crate) fn source(&self) -> (String, String, String) {
        (self.owner.clone(), self.name.clone(), self.source.clone())
    }
}
