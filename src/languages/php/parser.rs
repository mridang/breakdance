//! phpDocumentor input: the `structure.xml` that phpDocumentor's bundled `xml` template writes
//! (`php phpDocumentor.phar -d lib -t out --template=xml`, phpDocumentor 3.10.0), and the HTML
//! pages that `phpdoc -t out` writes. The `xml` file is the default PHP input and is read as
//! written.
//!
//! Decisions (id and origin rules follow the shared converter in `crate::languages::php::convert`):
//! - Ids come from `full_name` with the leading backslash dropped: `Ns\Cls`, `Ns\Cls::m()`,
//!   `Ns\Cls::$p`, `Ns\Cls::C`, `Ns\fn()`. `name` is the short name. Two classes named `C` in `N1`
//!   and `N4` therefore keep distinct ids.
//! - The XML has no native types. A parameter's type is its `<type>` element (phpDocumentor's
//!   resolved type), and `signature.returns` is the `@return` docblock type, so a method without
//!   `@return` has no `returns`. Native return types, `static`/`readonly` on properties and
//!   variadics are not in the file and are not invented.
//! - A member with `<inherited_from>` belongs to the class that declares it and is skipped here.
//! - Docblock tags arrive as attributes (`type`, `variable`, `description`); they are rebuilt into
//!   the `@tag type $var description` text that `crate::languages::php::doc` already parses, so
//!   `@throws`, `@internal`, `@deprecated` and `@template` behave the same in both readers.
//!
//! JSON: phpDocumentor has no JSON writer. A custom Twig template is the only JSON route; its
//! adapter is not written yet because that template has not been run.
//!
//! phpDocumentor HTML is read page by page: a class page through `class_page`, a file page of
//! namespace-level functions through `file_page`. Its gaps are listed in the unresolved notes.

use crate::base::html::Page;
use crate::languages::php::class_page::ClassPage;
use crate::languages::php::file_page::FilePage;
use crate::languages::php::model::{Class, Input, Method};
use crate::languages::php::xml;
use crate::languages::php::xml_symbol;
use crate::model::*;
use anyhow::{Context, Result, bail};

/// Parses a phpDocumentor 3.10 `structure.xml` into a [`Snapshot`].
pub fn adapt_xml(input: &str) -> Result<Snapshot> {
    xml_symbol::snapshot(&xml::parse(input)?)
}

/// What one HTML page holds: a class, or the namespace-level functions of a file.
enum PageRead {
    /// A class page, read into its class.
    Class(Class),
    /// A file page, read into its functions.
    Functions(Vec<Method>),
}

/// phpDocumentor HTML: one page per class (`classes/Ns-Cls.html`, from `phpdoc -t out`), and file
/// pages (`files/*.html`) for the namespace-level functions. The class page names its own class
/// only through its `classes/<Ns-Cls>.html` heading anchors; PHP identifiers never contain `-`, so
/// the dashed form maps back to `Ns\Cls` without loss.
///
/// Gaps (not in the rendered page, so not invented): `@internal` classes are not generated at all,
/// attributes and docblock `@param`/`@return` types are absent, `readonly` and promoted flags are
/// not shown, and extends, implements, traits and enum cases are not read from HTML.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    if pages.is_empty() {
        bail!("php HTML input needs at least one class or file page");
    }
    let reads = pages
        .iter()
        .enumerate()
        .map(|(i, text)| read_page(i, text))
        .collect::<Result<Vec<PageRead>>>()?;
    let (classes, functions) = split(reads);
    let snap = Input { classes, functions }.snapshot()?;
    Ok(Snapshot {
        source: SourceInfo {
            tool: "phpDocumentor".into(),
            tool_version: None,
            format_version: Some("phpdocumentor-html".into()),
        },
        unresolved: [
            snap.unresolved,
            vec![Unresolved {
                symbol: None,
                reason: "phpDocumentor HTML omits @internal classes, attributes, docblock types, \
                readonly and promoted flags; extends, implements, traits and enum cases are not \
                read from HTML; a function's `mixed` return is read as undeclared"
                    .into(),
            }],
        ]
        .concat(),
        ..snap
    })
}

/// Reads one HTML page, by its index for the error message. A page that is neither a class page
/// nor a file page with functions is an error.
fn read_page(index: usize, text: &str) -> Result<PageRead> {
    let page = Page::parse(text);
    let class_page = ClassPage::new(&page);
    if class_page.has_article() {
        return class_page
            .read()
            .with_context(|| format!("php HTML page {}", index + 1))
            .map(PageRead::Class);
    }
    let file_page = FilePage::new(&page);
    let found = file_page
        .functions()
        .with_context(|| format!("php HTML page {}", index + 1))?;
    if found.is_empty() && !file_page.has_article() {
        bail!(
            "php HTML page {} has neither a class nor a function article",
            index + 1
        );
    }
    Ok(PageRead::Functions(found))
}

/// Splits the page reads into the class records and the function records, each in page order.
fn split(reads: Vec<PageRead>) -> (Vec<Class>, Vec<Method>) {
    reads
        .into_iter()
        .fold((vec![], vec![]), |(classes, functions), read| match read {
            PageRead::Class(c) => (classes.into_iter().chain([c]).collect(), functions),
            PageRead::Functions(f) => (classes, functions.into_iter().chain(f).collect()),
        })
}
