//! The TypeScript dialect: reads one TypeDoc page into object entries, one per documented symbol,
//! with members nested and TypeScript specifics in `extra`.

use super::*;
use crate::base::html::{Dialect, Page};

mod accessors;
mod classes;
mod members;
mod pages;
mod signatures;
mod stamp;
mod supertypes;

pub(crate) use stamp::*;

/// Reads TypeDoc pages. The page's kind comes from its title, its members from `tsd-member`
/// sections, and getters and setters are merged into one property.
pub(crate) struct TypeScript;

impl Dialect for TypeScript {
    type Sig = TsSig;

    fn objects(&self, page: &Page) -> Result<Vec<Entry<TsSig>>> {
        let Some(p) = read_page(page) else {
            return Ok(vec![]);
        };
        let root = page.root();
        let mut out = match p.kind {
            PageKind::Function => pages::function(&p, root),
            PageKind::Variable | PageKind::TypeAlias => pages::value(&p, root),
            PageKind::Class | PageKind::Interface => classes::class(&p, root),
            PageKind::Enum => classes::enumeration(&p, root),
            PageKind::Namespace | PageKind::Module => pages::namespace(&p, root),
        };
        let package = one(root, "a.title").map(|e| Source::Text.read(e));
        for entry in &mut out {
            entry.extra.insert("package".into(), json!(package));
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;
