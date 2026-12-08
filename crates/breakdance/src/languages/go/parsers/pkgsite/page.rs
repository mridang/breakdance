//! One pkg.go.dev package page. The page spec names every element the reader takes: the title,
//! the import path the header shows and the overview paragraphs; each heading that names an
//! object, with the declarations, paragraphs and links of the blocks after it; and each
//! declaration of the constants and variables sections, with the paragraphs after it. `read` fills
//! the language's package model from those values.

use crate::base::html::spec::{Field, Member, PageSpec, Read, Record, Section};
use crate::base::html::{Node, Page};
use crate::languages::go::blocks::Block;
use crate::languages::go::model::{Object, Package};
use anyhow::{Result, anyhow};

/// The tool pkgsite's layout is named as in the snapshot's source.
const TOOL: &str = "godoc-html (pkg.go.dev layout)";

/// The blocks an object's heading may be followed by: declarations, the wrappers pkg.go.dev puts
/// them in, paragraphs and lists.
const BLOCKS: &str = "pre, div.Documentation-declaration, p, ul, ol";

/// The siblings after a constant or variable declaration, up to the next declaration.
const UNTIL_PRE: &str = ":not(pre)";

/// The page: its title, import path and overview, its object headings and its value blocks.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("title", "title", Read::Text),
        Field::within(
            "path",
            "[data-test-id=\"UnitHeader-importPath\"]",
            Read::Text,
        ),
        Field::within("overview", ".Documentation-overview p", Read::Text).many(),
    ]),
    &[
        Section::new(
            "h3[data-kind], h4[data-kind]",
            "heading",
            Record::new(&[
                Field::itself("id", Read::Attr("id")),
                Field::itself("kind", Read::Attr("data-kind")),
                Field::within("source", "a.Documentation-source", Read::Attr("href")),
                Field::after("docs", BLOCKS, Read::With(Block::paragraph)).many(),
                Field::after("decls", BLOCKS, Read::With(Block::code)).many(),
                Field::after("links", BLOCKS, Read::Each(Block::links)).many(),
            ]),
        ),
        Section::new(
            "section.Documentation-constants pre, section.Documentation-variables pre, \
             div.Documentation-typeConstant pre, div.Documentation-typeVariable pre",
            "value",
            Record::new(&[
                Field::itself("decls", Read::Raw).many(),
                Field::after("docs", UNTIL_PRE, Read::With(Block::paragraph)).many(),
                Field::itself("links", Read::Each(Block::links)).many(),
                Field::after("doc links", UNTIL_PRE, Read::Each(Block::links)).many(),
            ]),
        ),
    ],
);

/// Reads one pkg.go.dev package page into the package model. The import path is the header's,
/// else the title's; a page with neither is an error. The name is the title's, else the import
/// path's last segment.
pub(crate) fn read(text: &str) -> Result<Package> {
    let html = Page::parse(text);
    let values = PAGE
        .read(Node(html.root()))
        .ok_or_else(|| anyhow!("unread page"))?;
    let title = values.own.text("title").unwrap_or("");
    let parts: Vec<&str> = title.split(" - ").collect();
    let header = values.own.text("path");
    let header = header.map(|t| t.split_once(':').map_or(t, |(_, path)| path.trim()));
    let path = header
        .or_else(|| parts.get(1).copied().filter(|_| parts.len() >= 3))
        .filter(|path| !path.is_empty())
        .ok_or_else(|| anyhow!("go HTML page has no import path (pkg.go.dev layout)"))?
        .to_string();
    let name = match parts[0].strip_suffix(" package") {
        Some(name) => name.to_string(),
        None => path.rsplit('/').next().unwrap_or("").to_string(),
    };
    let doc = values.own.list("overview").join("\n\n");
    let objects = ["heading", "value"]
        .map(|kind| values.of_kind(kind))
        .into_iter()
        .flatten()
        .map(|member| object(&path, member))
        .collect();
    Ok(Package::new(TOOL, path, name, doc, objects))
}

/// The model object one member of the page spec reads as: a heading's object, or a value block.
fn object(path: &str, member: &Member) -> Object {
    let kind = match member.kind {
        "value" => "value",
        _ => member.values.text("kind").unwrap_or(""),
    };
    let pairs: Vec<String> = ["links", "doc links"]
        .into_iter()
        .flat_map(|field| member.values.list(field).iter().cloned())
        .collect();
    Object::new(
        path,
        member.values.text("id").unwrap_or(""),
        kind,
        member.values.text("source").map(str::to_string),
        member.values.list("docs").join("\n\n"),
        member.values.list("decls").to_vec(),
        &pairs,
    )
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
