//! Collects the links of a type page: each linked type by its link text, and the page's own type.

use super::link_target::LinkTarget;
use super::links::Links;
use super::region::Region;

/// The cross-reference links of a type page.
pub(crate) struct PageLinks<'a> {
    article: Region<'a>,
}

impl<'a> PageLinks<'a> {
    const XREF: &'static str = "a.xref";

    pub(crate) fn new(article: Region<'a>) -> Self {
        Self { article }
    }

    /// The link table: each linked type by its link text, then the page's own type name.
    pub(crate) fn read(&self, uid: &str) -> Links {
        let mut links = Links::default();
        for a in self.article.all(Self::XREF) {
            let text = Region(a).text();
            if text.is_empty() || !text.chars().all(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            if let Some(u) = a
                .value()
                .attr("href")
                .and_then(|h| LinkTarget::new(h, &text).uid())
            {
                links.add(text, u);
            }
        }
        links.add(own_name(uid), uid.to_string());
        links
    }
}

/// The page's own type name: the last segment of its uid, without generic arity.
fn own_name(uid: &str) -> String {
    uid.rsplit('.')
        .next()
        .unwrap_or(uid)
        .split('`')
        .next()
        .unwrap_or("")
        .to_string()
}
