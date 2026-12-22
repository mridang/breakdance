//! One pdoc 15 HTML page: the module it documents, and the classes, functions and variables it
//! holds with their members. The page spec names every element the reader takes, and the functions
//! below turn the values it reads into the shared model: a property is a variable pdoc shows under
//! its `def`, and a member that pdoc gives no signature for is left out.

use crate::base::html::spec::{Field, Member, PageSpec, Read, Record, Section};
use crate::base::html::{Docs, Entry, Node, Page};
use crate::languages::python::listing::Listing;
use crate::languages::python::model::{ArgKind, Parameter, PySig};
use crate::languages::python::signature::Callable;
use std::collections::BTreeMap;

/// The rendered docstring text of a module or object: paragraphs as blocks, preformatted text as
/// written.
const DOCSTRING: Docs = Docs {
    skip: &[],
    raw: &["pre"],
    blocks: &[
        "p",
        "pre",
        "ul",
        "ol",
        "table",
        "blockquote",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
    ],
};

/// The module's own fields: its dotted path from the title and its docstring.
const MODULE: Record = Record::new(&[
    Field::within("path", "section.module-info h1.modulename", Read::Text),
    Field::within(
        "docs",
        "section.module-info > .docstring",
        Read::Docs(&DOCSTRING),
    ),
]);

/// The kind a header's class names: `class`, `function` or `variable`.
fn header_kind(header: Node<'_>) -> Option<String> {
    ["class", "function", "variable"]
        .into_iter()
        .find(|kind| header.has_class(kind))
        .map(String::from)
}

/// One documented object: the id pdoc gives it (its dotted path relative to the module), the kind of
/// its header, its signature text, its decorators, the keyword its source block opens with, its
/// annotation, its default value, its base classes and its docstring.
const OBJECT: Record = Record::new(&[
    Field::itself("id", Read::Attr("id")),
    Field::within("kind", ":scope > .attr", Read::With(header_kind)),
    Field::within("signature", ":scope > .attr > .signature", Read::Text),
    Field::within("decorators", ":scope > .attr > .decorator", Read::Text).many(),
    Field::within("definition", ":scope > .pdoc-code .k", Read::Text),
    Field::within("header", ":scope > .attr > .def", Read::Text),
    Field::within("annotation", ":scope > .attr > .annotation", Read::Text),
    Field::within("value", ":scope > .attr > .default_value", Read::Text),
    Field::within("bases", ":scope > .attr .base", Read::Text).many(),
    Field::within("docs", ":scope > .docstring", Read::Docs(&DOCSTRING)),
]);

/// A member of a class: a `div` with the object's id, nested in the class's section.
const MEMBER: Section = Section::new("div.classattr[id]", "member", OBJECT).requiring("kind");

/// A top-level object: a section with the object's id, holding its members.
const OBJECT_SECTION: Section = Section::new("section[id]", "object", OBJECT)
    .requiring("kind")
    .nested(&[MEMBER]);

/// The page: its module's path and docstring, and every object on it. Only pages that name pdoc
/// as their generator are read.
const PAGE: PageSpec = PageSpec::new(MODULE, &[OBJECT_SECTION])
    .recognised_by(r#"meta[name="generator"][content^="pdoc "]"#)
    .requiring(&["path"]);

/// Reads one pdoc page as the module entry it documents, with its objects as members. Returns none
/// for a page that is not a pdoc module page.
pub(super) fn read(text: &str) -> Option<Entry<PySig>> {
    let page = Page::parse(text);
    let values = PAGE.read(Node(page.root()))?;
    let path = values.own.text("path")?.to_string();
    let module = Entry {
        docs: docs_of(values.own.text("docs")),
        members: values
            .members
            .iter()
            .filter_map(|object| entry(object, &path, false))
            .collect(),
        ..Entry::new("module", path, vec![], PySig::default())
    };
    Some(module)
}

/// The lines the page's objects are declared on, by dotted path. The page embeds the module's
/// source with its line numbers: a class, function or property is where the text of its own source
/// block is in that listing, on the `def` or `class` line below any decorators, and a variable, which has no block,
/// is on the one line of the module or of its class's body that declares it. An object the listing
/// does not hold, such as a re-export, and every object of a page built without source, has none.
pub(super) fn lines(text: &str) -> BTreeMap<String, u32> {
    let page = Page::parse(text);
    let root = Node(page.root());
    let mut lines = BTreeMap::new();
    let Some(path) = PAGE
        .read(root)
        .and_then(|values| values.own.text("path").map(String::from))
    else {
        return lines;
    };
    let code = root.first("section.module-info .pdoc-code");
    let Some(module) = code.and_then(listing) else {
        return lines;
    };
    let objects = root.all("section[id], div.classattr[id]");
    let blocks: BTreeMap<&str, Listing> = objects
        .iter()
        .filter_map(|object| {
            let block = listing(object.child(".pdoc-code")?)?;
            Some((object.attr("id")?, module.anchored(&block)?))
        })
        .collect();
    for object in &objects {
        let Some(id) = object.attr("id") else {
            continue;
        };
        let line = if object.child(".pdoc-code").is_some() {
            blocks.get(id).map(Listing::declaration)
        } else if !object.has(":scope > .attr.variable") {
            None
        } else {
            match id.rsplit_once('.') {
                None => module.variable(id, 0),
                Some((class, name)) => blocks
                    .get(class)
                    .and_then(|body| body.variable(name, body.indent() + 4)),
            }
        };
        if let Some(line) = line {
            lines.insert(format!("{path}.{}", placed(*object, id)), line);
        }
    }
    lines
}

/// The path below the module that the object with `id` is read at. pdoc gives a nested class a
/// section of its own, with the outer classes in its id, and the reader places that section by its
/// last name.
fn placed<'a>(object: Node<'_>, id: &'a str) -> &'a str {
    let section = match object.tag() {
        "section" => Some(object),
        _ => object.parent(),
    };
    let outer = section
        .and_then(|section| section.attr("id"))
        .and_then(|section| section.rsplit_once('.'))
        .map_or(0, |(outer, _)| outer.len() + 1);
    id.get(outer..).unwrap_or(id)
}

/// The numbered lines of one highlighted pdoc source block. Each line is a span that opens with
/// its number.
fn listing(code: Node<'_>) -> Option<Listing> {
    let spans = code.all("pre > span[id]");
    let first = spans.first()?.first(".linenos")?.text().parse().ok()?;
    let lines = spans
        .iter()
        .map(|span| {
            let number = span.first(".linenos").map_or(String::new(), Node::raw_text);
            let line = span.raw_text();
            let line = line.strip_prefix(number.as_str()).unwrap_or(&line);
            line.trim_end_matches(['\n', '\r']).to_string()
        })
        .collect();
    Some(Listing::new(first, lines))
}

/// The docstring text, or none when the object has none.
fn docs_of(text: Option<&str>) -> Option<String> {
    text.filter(|d| !d.is_empty()).map(String::from)
}

/// The labels a decorator list gives an object: the method kinds, `final` and `abstractmethod`.
fn labels_of(decorators: &[String]) -> Vec<String> {
    decorators
        .iter()
        .filter_map(|decorator| {
            let name = decorator.trim_start_matches('@').split('(').next()?.trim();
            match name.rsplit('.').next()? {
                last @ ("classmethod" | "staticmethod" | "property") => Some(last.to_string()),
                "final" => Some("final".to_string()),
                "abstractmethod" => Some("abstractmethod".to_string()),
                _ => None,
            }
        })
        .fold(Vec::new(), |mut labels, label| {
            if !labels.contains(&label) {
                labels.push(label);
            }
            labels
        })
}

/// Whether a class's decorators freeze it, as `@dataclass(frozen=True)` does.
fn frozen(decorators: &[String]) -> bool {
    decorators
        .iter()
        .any(|decorator| decorator.replace(' ', "").contains("frozen=True"))
}

/// The entry one member makes, or none when pdoc gives it no signature to read. pdoc shows no
/// signature for a generated method such as a dataclass's `__init__`, so such a method is not read.
/// `frozen` marks the attributes of a frozen class's body.
fn entry(member: &Member, module: &str, frozen_class: bool) -> Option<Entry<PySig>> {
    let values = &member.values;
    let id = values.text("id")?;
    let path = format!("{module}.{id}");
    let decorators = values.list("decorators");
    let mut labels = labels_of(decorators);
    if values.text("header") == Some("async def") {
        labels.push("async".to_string());
    }
    let docs = docs_of(values.text("docs"));
    let entry = match values.text("kind")? {
        "class" => {
            let frozen_here = frozen(decorators);
            let bases = values.list("bases").to_vec();
            let members = member
                .children
                .iter()
                .filter_map(|child| entry(child, module, frozen_here))
                .collect();
            Entry {
                bases,
                members,
                docs,
                ..Entry::new("class", path, labels, PySig::default())
            }
        }
        "function" => {
            let (mut params, returns) = Callable(values.text("signature")?).split();
            if path.ends_with(".__init__") {
                // pdoc shows a constructor with the class's call signature, which has no `self`.
                params.insert(0, receiver());
            }
            Entry {
                docs,
                ..Entry::new(
                    "function",
                    path,
                    labels,
                    PySig {
                        params,
                        returns,
                        ..Default::default()
                    },
                )
            }
        }
        _ if values.text("definition") == Some("def") => {
            labels.push("property".to_string());
            Entry {
                docs,
                ..Entry::new(
                    "function",
                    path,
                    labels,
                    PySig {
                        returns: annotation(values.text("annotation")),
                        ..Default::default()
                    },
                )
            }
        }
        _ => {
            if frozen_class {
                labels.push("frozen".to_string());
            }
            Entry {
                docs,
                ..Entry::new(
                    "attribute",
                    path,
                    labels,
                    PySig {
                        annotation: annotation(values.text("annotation")),
                        value: values.text("value").map(String::from),
                        ..Default::default()
                    },
                )
            }
        }
    };
    Some(entry)
}

/// The implicit `self` a method takes in front of its declared parameters.
fn receiver() -> Parameter {
    Parameter {
        name: "self".into(),
        kind: ArgKind::PositionalOrKeyword,
        annotation: None,
        default: None,
    }
}

/// The annotation text without the colon pdoc writes before it, or none when there is none.
fn annotation(text: Option<&str>) -> Option<String> {
    text.map(|t| t.trim_start_matches(':').trim())
        .filter(|t| !t.is_empty())
        .map(String::from)
}

#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
