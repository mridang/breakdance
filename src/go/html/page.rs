//! Reads one pkg.go.dev page into a package spec and the warnings for what it could not read.

use super::declarations::collect_declarations;
use super::dialect::GoDialect;
use super::header::package_identity;
use super::links::{Links, flatten};
use crate::base::html::{Page, Reader, collapse_whitespace};
use crate::go::dump::PackageSpec;

/// Parses one page into a package spec and the warnings for declarations that were not understood.
pub fn parse_page(text: &str) -> anyhow::Result<(PackageSpec, Vec<String>)> {
    let page = Page::parse(text);
    let title = page.first_text("title")?.unwrap_or_default();
    let (path, name, vis) = package_identity(&page, &title)?;
    let mut links = Links::new();
    let overview = page
        .select(".Documentation-overview p")?
        .into_iter()
        .map(|p| collapse_whitespace(&flatten(p, &path, &mut links)))
        .collect::<Vec<_>>()
        .join("\n\n");
    let objects = Reader { dialect: GoDialect }.objects(&page)?;
    let declared = collect_declarations(objects, &path, vis);
    let pkg = PackageSpec {
        import_path: path,
        name,
        doc: overview,
        visibility: vis.to_string(),
        types: declared.types,
        funcs: declared.funcs,
        values: declared.values,
    };
    Ok((pkg, declared.warnings))
}
