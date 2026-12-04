//! The namespace and assembly of a type page, from its `h6` headings.

use super::region::Region;

/// The header of a type page: its `Namespace:` and `Assembly:` headings.
pub(crate) struct PageHeader<'a> {
    article: Region<'a>,
}

impl<'a> PageHeader<'a> {
    const HEADINGS: &'static str = "h6";
    const NAMESPACE: &'static str = "Namespace:";
    const ASSEMBLY: &'static str = "Assembly:";

    pub(crate) fn new(article: Region<'a>) -> Self {
        Self { article }
    }

    /// The namespace named by the last `Namespace:` heading, empty when there is none.
    pub(crate) fn namespace(&self) -> String {
        self.headings()
            .filter_map(|t| {
                t.strip_prefix(Self::NAMESPACE)
                    .map(|v| v.trim().to_string())
            })
            .last()
            .unwrap_or_default()
    }

    /// The assembly named by the last `Assembly:` heading, without its `.dll`.
    pub(crate) fn assembly(&self) -> String {
        self.headings()
            .filter_map(|t| {
                t.strip_prefix(Self::ASSEMBLY)
                    .map(|v| v.trim().trim_end_matches(".dll").to_string())
            })
            .last()
            .unwrap_or_default()
    }

    fn headings(&self) -> impl Iterator<Item = String> + '_ {
        self.article
            .all(Self::HEADINGS)
            .into_iter()
            .map(|h| Region(h).text())
    }
}
