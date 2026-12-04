//! Reads one pkg.go.dev package page: its identity from the header, its overview, and every
//! documented object on it. The objects become the package's types, functions, methods and values, and the
//! warnings say what could not be read.

use super::decl::{func_spec, type_spec, value_specs};
use super::model::{Context, FuncSpec, Object, PackageSpec, TypeSpec, ValueSpec, Visibility};
use super::node::{Links, Rendered, collapsed, flatten};
use crate::base::html::{Page, has_class};
use anyhow::{Result, anyhow};
use scraper::ElementRef;

/// The page title, which names the package and carries its import path.
const TITLE: &str = "title";
/// The import path shown in the unit header.
const IMPORT_PATH: &str = "[data-test-id=\"UnitHeader-importPath\"]";
/// The paragraphs of the package overview.
const OVERVIEW: &str = ".Documentation-overview p";
/// Every heading that names an object.
const HEADINGS: &str = "h3[data-kind], h4[data-kind]";
/// The constants and variables sections, whose blocks declare values.
const VALUE_SECTIONS: &str = "section.Documentation-constants, section.Documentation-variables";
/// The class of the wrapper that holds a declaration block after a heading.
const DECLARATION_CLASS: &str = "Documentation-declaration";

/// Who a package is: its import path, its name and whether it is internal.
struct Identity {
    /// The import path.
    path: String,
    /// The package name.
    name: String,
    /// The visibility worked out from the import path.
    visibility: Visibility,
}

/// The declarations one package's objects read into, with the warnings for those that could not be
/// read.
struct Declared {
    /// The named types, with their methods attached.
    types: Vec<TypeSpec>,
    /// The package-level functions.
    funcs: Vec<FuncSpec>,
    /// The constants and variables.
    values: Vec<ValueSpec>,
    /// The warnings: objects that could not be read, then methods with no receiver on the page.
    warnings: Vec<String>,
}

/// What one object reads into. An object yields one record for its declaration or a warning, then a
/// value record for each later declaration block.
enum Read {
    /// A named type.
    Type(TypeSpec),
    /// A package-level function.
    Func(FuncSpec),
    /// A method, with the name of its receiver type.
    Method(String, FuncSpec),
    /// The constants or variables of one block.
    Values(Vec<ValueSpec>),
    /// A warning for an object that could not be read.
    Warn(String),
}

/// One block that follows a heading, read before it is classed as a declaration or a paragraph.
enum Block {
    /// A paragraph of the docstring.
    Doc(Rendered),
    /// A declaration block.
    Decl(Rendered),
}

/// What follows a heading: the first declaration, the docstring and every later declaration.
struct Following {
    /// The first declaration block, if any.
    decl: Option<String>,
    /// The docstring paragraphs joined by blank lines.
    docs: String,
    /// Every declaration block after the first.
    extra: Vec<String>,
    /// The links read from every block.
    links: Links,
}

/// Reads one whole pkg.go.dev page. Returns the package and the warnings for what could not be
/// read.
pub fn parse(text: &str) -> Result<(PackageSpec, Vec<String>)> {
    let page = Page::parse(text);
    let title = page.first_text(TITLE)?.unwrap_or_default();
    let identity = identity(&page, &title)?;
    let overview = overview(&page, &identity.path)?;
    let objects = objects(&page, &identity.path)?;
    let declared = collect(objects, &identity.path, identity.visibility);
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

/// The identity of the package: its import path from the header, or from the title when the header
/// has none, and its name from the title.
fn identity(page: &Page, title: &str) -> Result<Identity> {
    let parts: Vec<&str> = title.split(" - ").collect();
    let path = import_path_text(page)?
        .or_else(|| {
            parts
                .get(1)
                .filter(|_| parts.len() >= 3)
                .map(|p| p.to_string())
        })
        .filter(|p| !p.is_empty())
        .ok_or_else(|| anyhow!("go HTML page has no import path (pkg.go.dev layout)"))?;
    let name = parts
        .first()
        .and_then(|t| t.strip_suffix(" package"))
        .map(String::from)
        .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(&path).to_string());
    Ok(Identity {
        visibility: Visibility::of_path(&path),
        path,
        name,
    })
}

/// The import path shown in the header, without its label.
fn import_path_text(page: &Page) -> Result<Option<String>> {
    Ok(page
        .first_text(IMPORT_PATH)?
        .map(|t| match t.split_once(':') {
            Some((_, rest)) => rest.trim().to_string(),
            None => t,
        }))
}

/// The overview paragraphs, joined by blank lines.
fn overview(page: &Page, path: &str) -> Result<String> {
    Ok(page
        .select(OVERVIEW)?
        .into_iter()
        .map(|p| collapsed(p, path).text)
        .collect::<Vec<_>>()
        .join("\n\n"))
}

/// Every documented object on the page: the headings in document order, then one object per block
/// of a constants or variables section.
fn objects(page: &Page, path: &str) -> Result<Vec<Object>> {
    let headings = page
        .select(HEADINGS)?
        .into_iter()
        .map(|el| heading_object(el, path));
    let blocks = page
        .select(VALUE_SECTIONS)?
        .into_iter()
        .flat_map(|section| {
            section
                .descendants()
                .filter_map(ElementRef::wrap)
                .filter(|e| e.value().name() == "pre")
        })
        .map(|pre| value_block_object(pre, path));
    Ok(headings.chain(blocks).collect())
}

/// The object a heading names: its kind, its path and the blocks that follow it.
fn heading_object(el: ElementRef<'_>, own: &str) -> Object {
    let data_kind = el.value().attr("data-kind").unwrap_or("").to_string();
    let following = following(el, own);
    Object {
        kind: kind_of(&data_kind),
        id: el.value().attr("id").unwrap_or("").to_string(),
        data_kind,
        docs: following.docs,
        decl: following.decl,
        extra: following.extra,
        links: following.links,
    }
}

/// The entry kind a `data-kind` reads as. Anything but a function, method or type is unknown.
fn kind_of(data_kind: &str) -> &'static str {
    match data_kind {
        "function" => "function",
        "method" => "method",
        "type" => "type",
        _ => "unknown",
    }
}

/// The blocks after a heading, up to the first element that is not a block: preformatted
/// declarations, paragraphs, lists and declaration wrappers.
fn following(heading: ElementRef<'_>, own: &str) -> Following {
    let blocks: Vec<Block> = heading
        .next_siblings()
        .filter_map(ElementRef::wrap)
        .take_while(is_block)
        .filter_map(|sib| read_block(sib, own))
        .collect();
    let links = Links::of(
        blocks
            .iter()
            .flat_map(|b| b.rendered().links.iter().cloned())
            .collect(),
    );
    let docs = blocks
        .iter()
        .filter_map(|b| match b {
            Block::Doc(r) => Some(r.text.as_str()),
            Block::Decl(_) => None,
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let decls: Vec<&str> = blocks
        .iter()
        .filter_map(|b| match b {
            Block::Decl(r) => Some(r.text.as_str()),
            Block::Doc(_) => None,
        })
        .collect();
    Following {
        decl: decls.first().map(|d| d.to_string()),
        docs,
        extra: decls.iter().skip(1).map(|d| d.to_string()).collect(),
        links,
    }
}

impl Block {
    /// The text and links of the block.
    fn rendered(&self) -> &Rendered {
        match self {
            Block::Doc(r) | Block::Decl(r) => r,
        }
    }
}

/// Whether a sibling after a heading belongs to the object's blocks.
fn is_block(sib: &ElementRef<'_>) -> bool {
    match sib.value().name() {
        "pre" | "p" | "ul" | "ol" => true,
        "div" => has_class(sib, DECLARATION_CLASS),
        _ => false,
    }
}

/// Reads one block after a heading. A paragraph is docstring, a preformatted block or a declaration
/// wrapper is a declaration, and a list is skipped.
fn read_block(sib: ElementRef<'_>, own: &str) -> Option<Block> {
    match sib.value().name() {
        "p" => Some(Block::Doc(collapsed(sib, own))),
        "pre" => Some(Block::Decl(flatten(sib, own))),
        "div" => pre_in(sib).map(|pre| Block::Decl(flatten(pre, own))),
        _ => None,
    }
}

/// The first preformatted block inside a declaration wrapper.
fn pre_in(wrapper: ElementRef<'_>) -> Option<ElementRef<'_>> {
    wrapper
        .descendants()
        .filter_map(ElementRef::wrap)
        .find(|e| e.value().name() == "pre")
}

/// The object a constants or variables block is: its declaration and the paragraphs that follow it
/// before the next block.
fn value_block_object(pre: ElementRef<'_>, path: &str) -> Object {
    let decl = flatten(pre, path);
    let paragraphs: Vec<Rendered> = pre
        .next_siblings()
        .filter_map(ElementRef::wrap)
        .take_while(|s| s.value().name() != "pre")
        .filter(|s| s.value().name() == "p")
        .map(|p| collapsed(p, path))
        .collect();
    let docs = paragraphs
        .iter()
        .map(|p| p.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    let links = Links::of(
        decl.links
            .into_iter()
            .chain(paragraphs.into_iter().flat_map(|p| p.links))
            .collect(),
    );
    Object {
        kind: "value",
        id: String::new(),
        data_kind: String::new(),
        docs,
        decl: Some(decl.text),
        extra: vec![],
        links,
    }
}

/// Reads every object into its records, in object order.
fn collect(objects: Vec<Object>, path: &str, vis: Visibility) -> Declared {
    let reads: Vec<Read> = objects
        .into_iter()
        .flat_map(|object| read_object(object, path, vis))
        .collect();
    let types: Vec<TypeSpec> = reads
        .iter()
        .filter_map(|r| match r {
            Read::Type(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    let funcs: Vec<FuncSpec> = reads
        .iter()
        .filter_map(|r| match r {
            Read::Func(f) => Some(f.clone()),
            _ => None,
        })
        .collect();
    let methods: Vec<(String, FuncSpec)> = reads
        .iter()
        .filter_map(|r| match r {
            Read::Method(owner, m) => Some((owner.clone(), m.clone())),
            _ => None,
        })
        .collect();
    let values: Vec<ValueSpec> = reads
        .iter()
        .flat_map(|r| match r {
            Read::Values(v) => v.clone(),
            _ => vec![],
        })
        .collect();
    let read_warnings = reads.iter().filter_map(|r| match r {
        Read::Warn(w) => Some(w.clone()),
        _ => None,
    });
    let (types, attach_warnings) = attach_methods(types, methods);
    Declared {
        types,
        funcs,
        values,
        warnings: read_warnings.chain(attach_warnings).collect(),
    }
}

/// Reads one object by its kind: a value block, a function, a method or a type. Anything else, or
/// an object without a declaration, is reported as a warning instead. Declaration blocks after the
/// first are read as values.
fn read_object(object: Object, path: &str, vis: Visibility) -> Vec<Read> {
    let Object {
        kind,
        id,
        data_kind,
        docs,
        decl,
        extra,
        links,
    } = object;
    let Some(decl) = decl else {
        return vec![Read::Warn(format!("{id}: no declaration block"))];
    };
    let cx = Context {
        own: path,
        vis,
        links: &links,
    };
    let understood = match kind {
        "value" => return vec![Read::Values(value_specs(&decl, &docs, &cx))],
        "function" => func_spec(&decl, &docs, &cx).map(Read::Func),
        "method" => {
            let owner = id.split('.').next().unwrap_or("").to_string();
            func_spec(&decl, &docs, &cx).map(|f| Read::Method(owner, f))
        }
        "type" => type_spec(&decl, &docs, &cx).map(Read::Type),
        _ => {
            return vec![Read::Warn(format!("{id}: unknown data-kind `{data_kind}`"))];
        }
    };
    let head = match understood {
        Some(read) => read,
        None => Read::Warn(format!("{id}: declaration not understood")),
    };
    std::iter::once(head)
        .chain(extra.iter().map(|e| Read::Values(value_specs(e, "", &cx))))
        .collect()
}

/// Attaches each method to the type of its receiver. Methods whose receiver is not on the page are
/// returned as warnings instead, in method order.
fn attach_methods(
    types: Vec<TypeSpec>,
    methods: Vec<(String, FuncSpec)>,
) -> (Vec<TypeSpec>, Vec<String>) {
    let names: Vec<String> = types.iter().map(|t| t.name.clone()).collect();
    let owner_index = |owner: &str| names.iter().position(|n| n == owner);
    let warnings = methods
        .iter()
        .filter(|(owner, _)| owner_index(owner.as_str()).is_none())
        .map(|(owner, m)| format!("method {}: receiver type {owner} not on page", m.name))
        .collect();
    let attached = types
        .into_iter()
        .enumerate()
        .map(|(i, t)| {
            let owned = methods
                .iter()
                .filter(|(owner, _)| owner_index(owner.as_str()) == Some(i))
                .map(|(_, m)| m.clone());
            TypeSpec {
                methods: t.methods.into_iter().chain(owned).collect(),
                ..t
            }
        })
        .collect();
    (attached, warnings)
}
