//! One pdoc 15 HTML page: the module it documents, and the classes, functions and variables it
//! holds with their members. The page spec names every element the reader takes, and the functions
//! below turn the values it reads into the shared model: a property is a variable pdoc shows under
//! its `def`, and a member that pdoc gives no signature for is left out.

use crate::base::html::spec::{Field, Member, PageSpec, Read, Record, Section, Values};
use crate::base::html::{Docs, Entry, Node, Page};
use crate::languages::python::listing::Listing;
use crate::languages::python::model::{ArgKind, NOT_TOTAL, Parameter, PySig};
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

/// The decorator lines a source block opens with, one for each line, or none when it opens with
/// none. pdoc prints a decorator of a function above its signature, but gives a property no
/// decorator line, so the block's own text is the only place that names `@abc.abstractmethod`.
fn source_decorators(code: Node<'_>) -> Option<String> {
    let lines = listing(code)?.decorators();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// The header of the class a source block declares, with its spaces removed. pdoc's signature shows
/// the bases of a class but not its keywords, so `total=False` is only in the block's own text.
fn class_header(code: Node<'_>) -> Option<String> {
    listing(code)?.class_header()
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
    Field::within(
        "class_header",
        ":scope > .pdoc-code",
        Read::With(class_header),
    ),
    Field::within(
        "source_decorators",
        ":scope > .pdoc-code",
        Read::With(source_decorators),
    ),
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
        members: nested(
            values
                .members
                .iter()
                .filter_map(|object| entry(object, &path, false))
                .collect(),
            &path,
        ),
        ..Entry::new("module", path, vec![], PySig::default())
    };
    Some(module)
}

/// The entries with each nested class placed among the members of the class it is written in. pdoc
/// gives a nested class a section of its own, with the outer classes in its id, so it is read as
/// a member of the module. The owner is named by the id, so a class whose owner is not on the page
/// stays where it was read.
fn nested(entries: Vec<Entry<PySig>>, module: &str) -> Vec<Entry<PySig>> {
    entries.into_iter().fold(Vec::new(), |mut placed, entry| {
        let owner = entry
            .path
            .rsplit_once('.')
            .map(|(owner, _)| owner.to_string());
        let rest = match owner.filter(|owner| owner != module) {
            Some(owner) => match owned_by(&mut placed, &owner) {
                Some(class) => {
                    class.members.push(entry);
                    return placed;
                }
                None => entry,
            },
            None => entry,
        };
        placed.push(rest);
        placed
    })
}

/// The entry at `path` among `entries` or the members of any of them.
fn owned_by<'a>(entries: &'a mut [Entry<PySig>], path: &str) -> Option<&'a mut Entry<PySig>> {
    entries.iter_mut().find_map(|entry| {
        if entry.path == path {
            Some(entry)
        } else {
            owned_by(&mut entry.members, path)
        }
    })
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
            lines.insert(format!("{path}.{id}"), line);
        }
    }
    lines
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

/// What every kind of entry shares: its path, its labels and its docs.
struct Common {
    path: String,
    labels: Vec<String>,
    docs: Option<String>,
}

/// The entry one member makes, or none when pdoc gives it no signature to read. pdoc shows no
/// signature for a generated method such as a dataclass's `__init__`, so such a method is not read.
/// `frozen` marks the attributes of a frozen class's body.
fn entry(member: &Member, module: &str, frozen_class: bool) -> Option<Entry<PySig>> {
    let values = &member.values;
    let id = values.text("id")?;
    let decorators = values.list("decorators");
    let mut labels = labels_of(decorators);
    if values.text("header") == Some("async def") {
        labels.push("async".to_string());
    }
    let common = Common {
        path: format!("{module}.{id}"),
        labels,
        docs: docs_of(values.text("docs")),
    };
    match values.text("kind")? {
        "class" => Some(class_entry(member, module, common)),
        "function" => function_entry(values, common),
        _ if values.text("definition") == Some("def") => Some(property_entry(values, common)),
        _ => Some(attribute_entry(values, common, frozen_class)),
    }
}

/// The entry of a class, with the entries of its members.
fn class_entry(member: &Member, module: &str, common: Common) -> Entry<PySig> {
    let Common {
        path,
        mut labels,
        docs,
    } = common;
    let values = &member.values;
    let frozen_here = frozen(values.list("decorators"));
    if values
        .text("class_header")
        .is_some_and(|header| header.contains("total=False"))
    {
        labels.push(NOT_TOTAL.to_string());
    }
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

/// The entry of a function, or none when pdoc shows no signature for it.
fn function_entry(values: &Values, common: Common) -> Option<Entry<PySig>> {
    let Common { path, labels, docs } = common;
    let (mut params, returns) = Callable(values.text("signature")?).split();
    if path.ends_with(".__init__") {
        params.insert(0, receiver());
    }
    Some(Entry {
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
    })
}

/// The entry of a property, which pdoc shows as a variable defined with `def`.
fn property_entry(values: &Values, common: Common) -> Entry<PySig> {
    let Common {
        path,
        mut labels,
        docs,
    } = common;
    let written: Vec<String> = values
        .text("source_decorators")
        .map(|text| text.lines().map(String::from).collect())
        .unwrap_or_default();
    labels.extend(
        labels_of(&written)
            .into_iter()
            .filter(|label| label != "property"),
    );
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

/// The entry of a variable, marked frozen when its class is.
fn attribute_entry(values: &Values, common: Common, frozen_class: bool) -> Entry<PySig> {
    let Common {
        path,
        mut labels,
        docs,
    } = common;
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
