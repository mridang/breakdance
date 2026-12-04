//! One pkg.go.dev page read into a package spec and the warnings for what it could not read.

use super::declared::Declared;
use super::dialect::GoDialect;
use super::links::Links;
use super::package_header::PackageHeader;
use super::rendered::Rendered;
use crate::base::html::{Page, Reader};
use crate::languages::go::dump::PackageSpec;

/// A whole pkg.go.dev page.
pub struct PackagePage {
    page: Page,
}

impl PackagePage {
    /// The page title, which names the package and carries its import path.
    const TITLE: &'static str = "title";
    /// The paragraphs of the package overview.
    const OVERVIEW: &'static str = ".Documentation-overview p";

    /// Parses one page into a package spec and the warnings for declarations that were not
    /// understood.
    pub fn parse(text: &str) -> anyhow::Result<(PackageSpec, Vec<String>)> {
        let page = Self {
            page: Page::parse(text),
        };
        let title = page.page.first_text(Self::TITLE)?.unwrap_or_default();
        let identity = PackageHeader {
            page: &page.page,
            title: &title,
        }
        .identity()?;
        let overview = page.overview(&identity.path)?;
        let objects = Reader {
            dialect: GoDialect {
                path: identity.path.clone(),
            },
        }
        .objects(&page.page)?;
        let declared = Declared::collect(objects, &identity.path, identity.visibility);
        let spec = PackageSpec {
            import_path: identity.path,
            name: identity.name,
            doc: overview,
            visibility: identity.visibility.as_str().to_string(),
            types: declared.types,
            funcs: declared.funcs,
            values: declared.values,
        };
        Ok((spec, declared.warnings))
    }

    /// The overview paragraphs, joined by blank lines. Links in them are resolved but not kept.
    fn overview(&self, path: &str) -> anyhow::Result<String> {
        let mut links = Links::new();
        Ok(self
            .page
            .select(Self::OVERVIEW)?
            .into_iter()
            .map(|p| Rendered::new(p).text(path, &mut links))
            .collect::<Vec<_>>()
            .join("\n\n"))
    }
}
