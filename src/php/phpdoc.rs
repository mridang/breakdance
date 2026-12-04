//! phpDocumentor input: the `structure.xml` that phpDocumentor's bundled `xml` template writes
//! (`php phpDocumentor.phar -d lib -t out --template=xml`, phpDocumentor 3.10.0). This is the
//! default PHP input: the file is the tool's own output and is read as written.
//!
//! Decisions (id and origin rules follow the shared converter in `crate::php::convert`):
//! - Ids come from `full_name` with the leading backslash dropped: `Ns\Cls`, `Ns\Cls::m()`,
//!   `Ns\Cls::$p`, `Ns\Cls::C`, `Ns\fn()`. `name` is the short name. Two classes named `C` in
//!   `N1` and `N4` therefore keep distinct ids.
//! - The XML has no native types. A parameter's type is its `<type>` element (phpDocumentor's
//!   resolved type), and `signature.returns` is the `@return` docblock type, so a method without
//!   `@return` has no `returns`. Native return types, `static`/`readonly` on properties and
//!   variadics are not in the file and are not invented.
//! - A member with `<inherited_from>` belongs to the class that declares it and is skipped here.
//! - Docblock tags arrive as attributes (`type`, `variable`, `description`); they are rebuilt into
//!   the `@tag type $var description` text that `crate::php::convert` already parses, so `@throws`,
//!   `@internal`, `@deprecated` and `@template` behave the same in both readers.
//!
//! JSON: phpDocumentor has no JSON writer. A custom Twig template
//! is the only JSON route; its adapter is not written yet because that template has not been run.

mod callable;
mod class;
mod decls;
mod docs;
mod html;
mod members;
mod names;
mod parse;
mod tree;
mod xml;
pub use xml::adapt_xml;

use crate::base::html::Page;
use crate::model::*;
use crate::php::input::Input;
use crate::php::phpdoc::html::{ClassPage, FilePage};
use anyhow::Context;
use anyhow::{Result, bail};

/// phpDocumentor HTML: one page per class (`classes/Ns-Cls.html`, from `phpdoc -t out`). The page
/// names its own class only through its `classes/<Ns-Cls>.html` heading anchors; PHP identifiers
/// never contain `-`, so the dashed form maps back to `Ns\Cls` without loss. Each page is read
/// into the typed input of `crate::php::input`, which `crate::php::convert` turns into symbols.
///
/// Gaps (not in the rendered page, so not invented): `@internal` classes are not generated at all,
/// attributes and docblock `@param`/`@return` types are absent, `readonly` and promoted flags are
/// not shown, and extends, implements, traits and enum cases are not read from HTML.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    if pages.is_empty() {
        bail!("php HTML input needs at least one class or file page");
    }
    let mut classes = Vec::with_capacity(pages.len());
    let mut functions = vec![];
    for (i, text) in pages.iter().enumerate() {
        let page = Page::parse(text);
        let class_page = ClassPage::new(&page);
        if class_page.has_article() {
            classes.push(
                class_page
                    .read()
                    .with_context(|| format!("php HTML page {}", i + 1))?,
            );
        } else {
            let file_page = FilePage::new(&page);
            let found = file_page
                .functions()
                .with_context(|| format!("php HTML page {}", i + 1))?;
            if found.is_empty() && !file_page.has_article() {
                bail!(
                    "php HTML page {} has neither a class nor a function article",
                    i + 1
                );
            }
            functions.extend(found);
        }
    }
    let mut snap = Input { classes, functions }.snapshot()?;
    snap.source = SourceInfo {
        tool: "phpDocumentor".into(),
        tool_version: None,
        format_version: Some("phpdocumentor-html".into()),
    };
    snap.unresolved.push(Unresolved {
        symbol: None,
        reason: "phpDocumentor HTML omits @internal classes, attributes, docblock types, readonly \
        and promoted flags; extends, implements, traits and enum cases are not read from HTML; a \
        function's `mixed` return is read as undeclared"
            .into(),
    });
    Ok(snap)
}
