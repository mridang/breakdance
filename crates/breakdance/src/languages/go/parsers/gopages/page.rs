//! One gopages package page. gopages renders the old godoc templates as static files: a package
//! page is titled `<name> - GoPages`, has its name in an `h1` as `Package <name>` (or `Command
//! <binary>` for a command, which is package `main`), lists its files
//! as `/src/<import path>/<file>.go.html` links, and gives each exported object an `h2` (for a
//! function or a type) or an `h3` (for a method) whose `id` is the object's name, with its
//! declaration in the `pre` that follows and its paragraphs after that. Constants and variables
//! sit in `h2` sections that have a `pre` per declaration block.

use crate::base::html::{Node, Page};
use crate::languages::go::blocks::Block;
use crate::languages::go::model::{Object, Package};
use anyhow::{Result, anyhow};

/// The tool gopages is named as in the snapshot's source.
const TOOL: &str = "gopages";

/// The `h2` sections that hold constants and variables, each `pre` of which is one value block.
const VALUE_SECTIONS: [&str; 2] = ["pkg-constants", "pkg-variables"];

/// Reads one gopages page into the package model. A page that is not a package page, such as a
/// directory listing, a source file, the package index or a 404, is `None`: it carries no package
/// to read, so it is skipped. A package page with no source link has no import path to read.
pub(crate) fn read(text: &str) -> Result<Option<Package>> {
    let page = Page::parse(text);
    let Some(heading) = page.select("h1")?.into_iter().next() else {
        return Ok(None);
    };
    let heading = Node(heading).text();
    let (name, command) = match heading.split_once(' ') {
        Some(("Package", name)) => (name.trim(), false),
        // A command's page is headed `Command <binary>`, and its package is always `main`.
        Some(("Command", _)) => ("main", true),
        _ => return Ok(None),
    };
    if name.is_empty() {
        return Ok(None);
    }
    let Some(path) = import_path(&page) else {
        // A command links none of its files, so its import path is not on the page. A `main`
        // package exports nothing another module can import, so the command is skipped.
        if command {
            return Ok(None);
        }
        return Err(anyhow!(
            "gopages page of {name} links no source file to read its path"
        ));
    };
    let doc = page
        .select("#pkg-overview p")?
        .into_iter()
        .map(|p| Node(p).text())
        .collect::<Vec<_>>()
        .join("\n\n");
    let objects = objects(&page, &path)?;
    let files = files(&page, &path);
    let package = Package::new(TOOL, path, name.to_string(), doc, objects);
    Ok(Some(package.with_files(files)))
}

/// The files of the package the page lists: each `/src/<import path>/<file>.go.html` link that
/// names no line, without the test files. godoc lists the files that make up the package, so a
/// package that lists one has every declaration in it, even a constant or variable, whose block
/// links no source.
fn files(page: &Page, path: &str) -> Vec<String> {
    let links = page.select("a[href]").unwrap_or_default();
    let mut files: Vec<String> = links
        .into_iter()
        .filter_map(|a| {
            let href = Node(a).attr("href")?;
            let (dir, file) = href.strip_prefix("/src/")?.rsplit_once('/')?;
            let file = file.strip_suffix(".go.html")?;
            let listed = dir == path && !file.contains(['#', '?']);
            (listed && !file.ends_with("_test")).then(|| format!("{file}.go"))
        })
        .collect();
    files.sort();
    files.dedup();
    files
}

/// The import path of the package: the directory of its first source file link, which is under
/// `/src/`, since every file a package page lists sits in the package's own directory.
fn import_path(page: &Page) -> Option<String> {
    let links = page.select("a[href]").ok()?;
    links.into_iter().find_map(|a| {
        let href = Node(a).attr("href")?;
        let path = href.split(['#', '?']).next()?;
        let (dir, file) = path.strip_prefix("/src/")?.rsplit_once('/')?;
        file.ends_with(".go.html").then(|| dir.to_string())
    })
}

/// One object being read: its heading or value block, and the blocks after it so far.
#[derive(Default)]
struct Draft {
    /// The heading's id, empty for a value block.
    id: String,
    /// `value` for a value block, otherwise `function`, `method` or `type`.
    kind: String,
    /// The source link of the heading, as `Source` reads it.
    source: Option<String>,
    /// The paragraphs after the heading or declaration.
    docs: Vec<String>,
    /// The declarations, in order.
    decls: Vec<String>,
    /// The `text href` link pairs of its blocks, in order.
    pairs: Vec<String>,
}

impl Draft {
    /// Ends the draft as a model object of the package at `path`.
    fn finish(self, path: &str) -> Object {
        Object::new(
            path,
            &self.id,
            &self.kind,
            self.source,
            self.docs.join("\n\n"),
            self.decls,
            &self.pairs,
        )
    }
}

/// The objects of a package page, in document order: each function, method and type heading with
/// the blocks after it, and each declaration block of a constants or variables section.
fn objects(page: &Page, path: &str) -> Result<Vec<Object>> {
    let mut drafts: Vec<Draft> = Vec::new();
    let mut values = false;
    let mut current: Option<Draft> = None;
    for el in page.select("h2, h3, pre, p")? {
        let node = Node(el);
        match node.tag() {
            "h2" | "h3" => {
                drafts.extend(current.take());
                let id = node.attr("id").unwrap_or("");
                values = VALUE_SECTIONS.contains(&id);
                current = heading(node, id);
            }
            "pre" if values => {
                drafts.extend(current.take());
                current = Some(Draft {
                    kind: "value".into(),
                    decls: Block::code(node).into_iter().collect(),
                    pairs: Block::links(node),
                    ..Draft::default()
                });
            }
            "pre" => {
                if let Some(draft) = current.as_mut() {
                    draft.decls.extend(Block::code(node));
                    draft.pairs.extend(Block::links(node));
                }
            }
            _ => {
                if let Some(draft) = current.as_mut() {
                    draft.docs.extend(Block::paragraph(node));
                    draft.pairs.extend(Block::links(node));
                }
            }
        }
    }
    drafts.extend(current);
    Ok(drafts.into_iter().map(|draft| draft.finish(path)).collect())
}

/// The draft of a function, method or type heading. Any other heading, such as a section's `h2`
/// with a `pkg-` id, or an example, starts no object, so the blocks after it are read by nothing.
fn heading(node: Node<'_>, id: &str) -> Option<Draft> {
    if id.is_empty() || id.starts_with("pkg-") {
        return None;
    }
    let text = node.text();
    let kind = match text.split_whitespace().next()? {
        "func" if id.contains('.') => "method",
        "func" => "function",
        "type" => "type",
        _ => return None,
    };
    Some(Draft {
        id: id.to_string(),
        kind: kind.to_string(),
        source: source(node),
        ..Draft::default()
    })
}

/// The source link of a heading, with gopages' `.go.html` page name read as the `.go` file it
/// shows, so that `Source` reads its file and line the way it reads pkgsite's links.
fn source(node: Node<'_>) -> Option<String> {
    node.all("a")
        .into_iter()
        .filter_map(|a| a.attr("href"))
        .find(|href| href.starts_with("/src/"))
        .map(|href| href.replacen(".go.html", ".go", 1))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
