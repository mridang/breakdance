//! The mkdocstrings-python dialect: its page layout (declared with the shared `LayoutDialect`), its
//! signature parts, and the refinements the layout cannot express (a property reads as a function,
//! and a method gets an implicit `self`). The source blocks the layout does not read are declared
//! as a page spec of their own, read into the place each object is defined in.

use crate::base::html::spec::{Field, PageSpec, Read, Record, Section};
use crate::base::html::{Entry, Layout, LayoutDialect, Node, Page, Reader};
use crate::languages::python::listing::Listing;
use crate::languages::python::model::{ArgKind, Parameter, Place, PySig};
use crate::languages::python::signature::{Attribute, Callable};
use crate::model::Location;
use anyhow::Result;

/// The collapsible blocks right inside an object's body: its source block, which follows the
/// docstring, among the docstring's own collapsible admonitions.
const BLOCKS: &str = ":scope > div.doc-contents > details";

/// The ids an object's heading may carry: the heading is a direct child of the object.
const HEADING_IDS: &str = ":scope > h1[id], :scope > h2[id], :scope > h3[id], :scope > h4[id], \
    :scope > h5[id], :scope > h6[id]";

/// The signatures of the overloads of a function, which the page lists above its docstring.
const OVERLOADS: &str = ":scope > div.doc-overloads > div.doc-signature";

/// The source blocks of a page: every object, by its heading's id, with the file its source block
/// names and the first line the block numbers. Modules carry no source block.
const SOURCES: PageSpec = PageSpec::new(
    Record::new(&[]),
    &[Section::new(
        "div.doc-object",
        "object",
        Record::new(&[
            Field::within("path", HEADING_IDS, Read::Attr("id")),
            Field::within("file", BLOCKS, Read::With(Source::file)).many(),
            Field::within("line", BLOCKS, Read::With(Source::declared)).many(),
            Field::within("def", BLOCKS, Read::With(Source::definition)),
            Field::within("decorators", BLOCKS, Read::Each(Source::decorators)).many(),
            Field::within("members", BLOCKS, Read::Each(Source::members)).many(),
            Field::within("overloads", OVERLOADS, Read::Text).many(),
        ]),
    )
    .requiring("path")],
);

/// The mkdocstrings-python dialect.
pub(super) struct PyDialect;

impl LayoutDialect for PyDialect {
    /// The mkdocstrings-python page layout: the object wrapper, its kinds, labels and bases.
    const LAYOUT: Layout = Layout {
        object: "div.doc-object",
        kinds: &[
            ("doc-module", "module"),
            ("doc-class", "class"),
            ("doc-function", "function"),
            ("doc-attribute", "attribute"),
        ],
        anchors: &[("module", "a[id]")],
        heading: "h1, h2, h3, h4, h5, h6",
        signature: "code",
        labels: "span.doc-labels small.doc-label",
        contents: "doc-contents",
        docs_skip: ".doc-children, .doc-class-bases, table, :has(.doc-section-title), \
            details.mkdocstrings-source, details.quote:has(summary > code)",
        bases: "p.doc-class-bases code",
        nests_in: &["module", "class"],
    };
    /// The parsed signature each object carries.
    type Sig = PySig;

    /// Parses an object's signature text by its kind: a function's parameters and return type, a
    /// property's return type, or an attribute's annotation and value.
    fn parse_sig(&self, kind: &str, sig: &str, labels: &[String]) -> PySig {
        match kind {
            "function" => {
                let (params, returns) = Callable(sig).split();
                PySig {
                    params,
                    returns,
                    ..Default::default()
                }
            }
            "attribute" if labels.iter().any(|l| l == "property") => PySig {
                returns: Attribute(sig).split().0,
                ..Default::default()
            },
            "attribute" => {
                let (annotation, value) = Attribute(sig).split();
                PySig {
                    annotation,
                    value,
                    ..Default::default()
                }
            }
            _ => PySig::default(),
        }
    }

    /// Refines one entry once it is read. A function nested in a class gets the implicit receiver
    /// in front of its parameters, unless it is static. An attribute labelled `property` becomes a
    /// function, whose return type is its annotation.
    fn refine(&self, e: Entry<PySig>, parent_kind: Option<&str>) -> Entry<PySig> {
        let property = e.labels.iter().any(|l| l == "property");
        let staticmethod = e.labels.iter().any(|l| l == "staticmethod");
        match e.kind {
            "function" if parent_kind == Some("class") && !staticmethod => Entry {
                sig: PySig {
                    params: std::iter::once(Parameter::receiver())
                        .chain(e.sig.params)
                        .collect(),
                    ..e.sig
                },
                ..e
            },
            "attribute" if property => Entry {
                kind: "function",
                ..e
            },
            _ => e,
        }
    }
}

impl PyDialect {
    /// Reads the objects of one rendered page, refined by the dialect as each is read.
    pub(super) fn read_page(text: &str) -> Result<Vec<Entry<PySig>>> {
        let reader = Reader { dialect: PyDialect };
        let entries = reader.objects(&Page::parse(text))?;
        let defs = Definitions {
            definitions: Self::read_definitions(text),
            decorators: Self::read_decorators(text),
            annotations: Self::read_annotations(text),
            overloads: Self::read_overloads(text),
        };
        Ok(entries.into_iter().map(|e| defs.apply(e, false)).collect())
    }

    /// The annotations a rendered page's class bodies write for their attributes, each by the
    /// dotted path of the attribute. The page's attribute headings do not carry them.
    pub(super) fn read_annotations(text: &str) -> Vec<(String, String)> {
        let page = Page::parse(text);
        let Some(values) = SOURCES.read(Node(page.root())) else {
            return vec![];
        };
        let mut annotations = vec![];
        for object in &values.members {
            let Some(path) = object.values.text("path") else {
                continue;
            };
            for member in object.values.list("members") {
                if let Some((name, annotation)) = member.split_once(": ") {
                    annotations.push((format!("{path}.{name}"), annotation.to_string()));
                }
            }
        }
        annotations
    }

    /// The definitions a rendered page's source blocks hold, each with the dotted path of the
    /// object it belongs to: the text after its `def` keyword.
    pub(super) fn read_definitions(text: &str) -> Vec<(String, String)> {
        let page = Page::parse(text);
        let Some(values) = SOURCES.read(Node(page.root())) else {
            return vec![];
        };
        values
            .members
            .iter()
            .filter_map(|object| {
                let path = object.values.text("path")?.to_string();
                let def = object.values.text("def")?.to_string();
                Some((path, def))
            })
            .collect()
    }

    /// The overload signatures each function of one rendered page lists, by the dotted path of the
    /// function.
    pub(super) fn read_overloads(text: &str) -> Vec<(String, Vec<String>)> {
        let page = Page::parse(text);
        let Some(values) = SOURCES.read(Node(page.root())) else {
            return vec![];
        };
        values
            .members
            .iter()
            .filter_map(|object| {
                let path = object.values.text("path")?.to_string();
                let found: Vec<String> = object.values.list("overloads").to_vec();
                (!found.is_empty()).then_some((path, found))
            })
            .collect()
    }

    /// The decorators the source blocks of one rendered page write above their definitions, each
    /// with the dotted path of the object it belongs to, by name without its arguments.
    pub(super) fn read_decorators(text: &str) -> Vec<(String, Vec<String>)> {
        let page = Page::parse(text);
        let Some(values) = SOURCES.read(Node(page.root())) else {
            return vec![];
        };
        values
            .members
            .iter()
            .filter_map(|object| {
                let path = object.values.text("path")?.to_string();
                let names = object
                    .values
                    .list("decorators")
                    .iter()
                    .map(String::from)
                    .collect();
                Some((path, names))
            })
            .collect()
    }

    /// The numbered source of each object of one rendered page that has one, by the dotted path
    /// of the object.
    pub(super) fn read_listings(text: &str) -> Vec<(String, Listing)> {
        let page = Page::parse(text);
        let root = Node(page.root());
        root.all("div.doc-object.doc-class")
            .into_iter()
            .filter_map(|object| {
                let path = object.first(HEADING_IDS)?.attr("id")?.to_string();
                let blocks = object.all(BLOCKS);
                let listing = blocks.into_iter().find_map(Source::listing)?;
                Some((path, listing))
            })
            .collect()
    }

    /// The places the source blocks of one rendered page name, each with the dotted path of the
    /// object the block belongs to: the file and first line, or the file alone when the block
    /// numbers no lines.
    pub(super) fn read_places(text: &str) -> Vec<(String, Place)> {
        let page = Page::parse(text);
        let Some(values) = SOURCES.read(Node(page.root())) else {
            return vec![];
        };
        values
            .members
            .iter()
            .filter_map(|object| {
                let path = object.values.text("path")?.to_string();
                let file = object.values.list("file").first()?.clone();
                let line = object.values.list("line").first();
                let place = match line.and_then(|l| l.parse::<u32>().ok()) {
                    Some(line) => Place::Exact(Location {
                        linked: false,
                        file,
                        line: Some(line),
                    }),
                    None => Place::File(file),
                };
                Some((path, place))
            })
            .collect()
    }
}

/// The definitions and decorators a page's source blocks hold, by the dotted path of their object.
/// The heading of a function can drop the `/` that marks its positional-only parameters; its
/// definition keeps it. A decorator the heading does not show, such as `@final`, is read here.
struct Definitions {
    /// The text after the `def` keyword of each definition.
    definitions: Vec<(String, String)>,
    /// The decorator names above each definition or class.
    decorators: Vec<(String, Vec<String>)>,
    /// The annotation of each class attribute, by the dotted path of the attribute.
    annotations: Vec<(String, String)>,
    /// The overload signatures of each function, by the dotted path of the function.
    overloads: Vec<(String, Vec<String>)>,
}

impl Definitions {
    /// The entry with its members, its parameters restored from its definition when the heading
    /// lost the positional-only marker, and its parameter annotations and return type read from
    /// its definition when the heading omits them. An attribute takes its annotation from its
    /// class body, and an attribute of a frozen dataclass is marked `frozen`. `frozen` is set when
    /// the entry's container is a frozen dataclass.
    fn apply(&self, e: Entry<PySig>, frozen: bool) -> Entry<PySig> {
        let frozen_here = e.kind == "class"
            && self
                .decorators
                .iter()
                .any(|(path, names)| *path == e.path && names.iter().any(|n| n == "frozen"));
        let members = e
            .members
            .into_iter()
            .map(|m| self.apply(m, frozen_here))
            .collect();
        let definition = self.definitions.iter().find(|(path, _)| *path == e.path);
        let params = match (e.kind, definition) {
            ("function", Some((_, def))) => Self::annotated(Self::restored(e.sig.params, def), def),
            ("function", None) => Self::unsettled(e.sig.params),
            _ => e.sig.params,
        };
        let returns = match (e.kind, definition) {
            ("function", Some((_, def))) => {
                e.sig.returns.clone().or_else(|| Callable(def).split().1)
            }
            _ => e.sig.returns.clone(),
        };
        let annotation = match (e.kind, &e.sig.annotation) {
            ("attribute", None) => self
                .annotations
                .iter()
                .find(|(path, _)| *path == e.path)
                .map(|(_, annotation)| annotation.clone()),
            _ => e.sig.annotation.clone(),
        };
        let finals = self.decorators.iter().any(|(path, names)| {
            *path == e.path && names.iter().any(|n| n.rsplit('.').next() == Some("final"))
        });
        let labels = e
            .labels
            .iter()
            .cloned()
            .chain(finals.then(|| "final".to_string()))
            .chain((frozen && e.kind == "attribute").then(|| "frozen".to_string()))
            .chain(
                self.overloads
                    .iter()
                    .filter(|(path, _)| *path == e.path)
                    .flat_map(|(_, found)| found.iter().map(|text| format!("overload:{text}"))),
            )
            .collect();
        Entry {
            sig: PySig {
                params,
                returns,
                annotation,
                ..e.sig
            },
            members,
            labels,
            ..e
        }
    }

    /// The parameters with the annotation their definition gives, for each one the heading left
    /// unannotated. The heading of a callable does not show annotations in every renderer setup.
    fn annotated(params: Vec<Parameter>, def: &str) -> Vec<Parameter> {
        let (written, _) = Callable(def).split();
        params
            .into_iter()
            .map(|p| {
                let annotation = written
                    .iter()
                    .find(|w| w.name == p.name)
                    .and_then(|w| w.annotation.clone());
                match (&p.annotation, annotation) {
                    (None, Some(annotation)) => Parameter {
                        annotation: Some(annotation),
                        ..p
                    },
                    _ => p,
                }
            })
            .collect()
    }

    /// The parameters of a function with no source block to settle them. When the heading marks
    /// no positional-only parameter, its positional-or-keyword ones may be positional-only too, so
    /// their kind is unknown. A heading that marks one is taken as it is.
    fn unsettled(params: Vec<Parameter>) -> Vec<Parameter> {
        if params.iter().any(|p| p.kind == ArgKind::PositionalOnly) {
            return params;
        }
        params
            .into_iter()
            .map(|p| {
                if p.kind == ArgKind::PositionalOrKeyword {
                    Parameter {
                        kind: ArgKind::Unknown,
                        ..p
                    }
                } else {
                    p
                }
            })
            .collect()
    }

    /// The parameters with the positional-only ones of the definition marked as such, when the
    /// heading marks none and the definition marks some.
    fn restored(params: Vec<Parameter>, def: &str) -> Vec<Parameter> {
        let (written, _) = Callable(def).split();
        let marked = |name: &str| {
            written
                .iter()
                .any(|w| w.kind == ArgKind::PositionalOnly && w.name == name)
        };
        let heading_marks = params.iter().any(|p| p.kind == ArgKind::PositionalOnly);
        if heading_marks {
            return params;
        }
        params
            .into_iter()
            .map(|p| {
                if marked(&p.name) {
                    Parameter {
                        kind: ArgKind::PositionalOnly,
                        ..p
                    }
                } else {
                    p
                }
            })
            .collect()
    }
}

/// An object's source block: a `details` element whose summary names the file in a `code`
/// element (`Source code in <code>pkg/mod.py</code>`) and whose highlighted code numbers its lines.
struct Source;

impl Source {
    /// The text after the `def` keyword of the definition a source block holds, or none when the
    /// block holds no definition. The code's last `pre` holds it, after any block of line numbers. Its parameters and body follow the name.
    fn definition(block: Node<'_>) -> Option<String> {
        Self::file(block)?;
        let code = block.all("pre").last()?.text();
        let at = code.find("def ")?;
        Some(code[at + 4..].to_string())
    }

    /// The decorators written above the definition a source block holds, by name without their
    /// arguments, such as `final` for `@typing.final`. A `dataclass` decorator that sets
    /// `frozen=True` also adds the name `frozen`, because its fields cannot be assigned. The code's
    /// last `pre` holds the code, after any block of line numbers.
    fn decorators(block: Node<'_>) -> Vec<String> {
        if Self::file(block).is_none() {
            return vec![];
        }
        let Some(code) = block.all("pre").last().map(|pre| pre.raw_text()) else {
            return vec![];
        };
        code.lines()
            .map(str::trim)
            .take_while(|line| line.starts_with('@'))
            .flat_map(|line| {
                let name = line.trim_start_matches('@');
                let name = name.split('(').next().unwrap_or("").trim().to_string();
                let frozen = line.replace(' ', "").contains("frozen=True");
                std::iter::once(name).chain(frozen.then(|| "frozen".to_string()))
            })
            .collect()
    }

    /// The annotated attributes a class's source block writes at the top of its body, each as
    /// `name: annotation`. Only lines indented one level (four spaces) count, so a method's body
    /// and the lines of a docstring are not read as attributes.
    fn members(block: Node<'_>) -> Vec<String> {
        if Self::file(block).is_none() {
            return vec![];
        }
        let Some(code) = block.all("pre").last().map(|pre| pre.raw_text()) else {
            return vec![];
        };
        let mut in_docstring = false;
        let mut members = vec![];
        for line in code.lines() {
            let text = line.trim();
            let quotes = text.matches("\"\"\"").count();
            if in_docstring {
                in_docstring = quotes % 2 == 0;
                continue;
            }
            let indent = line.len() - line.trim_start().len();
            if indent == 4 {
                members.extend(Self::annotated_member(text));
            }
            in_docstring = quotes % 2 == 1;
        }
        members
    }

    /// The `name: annotation` text of one line of a class body, when the line annotates a plain
    /// name. A value after the annotation is left out.
    fn annotated_member(text: &str) -> Option<String> {
        let (name, _) = text.split_once(':')?;
        let name = name.trim();
        let plain = !name.is_empty()
            && name.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit());
        if !plain {
            return None;
        }
        let (annotation, _) = Attribute(text).split();
        annotation.map(|annotation| format!("{name}: {annotation}"))
    }

    /// The elements that number the lines of a highlighted block, in the table, inline and
    /// `pymdownx-inline` styles.
    const NUMBERS: &'static str = ".linenos, .linenodiv, [data-linenos]";

    /// The file a source block's summary names, or none for a block that is not a source block.
    fn file(block: Node<'_>) -> Option<String> {
        let file = block.child("summary")?.child("code")?.text();
        let code = block.has(".highlight, pre");
        (code && !file.is_empty()).then(|| file.replace('\\', "/"))
    }

    /// The numbered code of a source block, or none when it numbers no lines. In the inline
    /// style the numbers stand in the code, in front of each line, and are taken off.
    fn listing(block: Node<'_>) -> Option<Listing> {
        let first = Self::line(block)?.parse().ok()?;
        let code = block.all("pre").into_iter().last()?;
        let numbers = code.all(".linenos");
        let text = code.raw_text();
        let lines = text
            .lines()
            .enumerate()
            .map(|(i, line)| {
                let number = numbers.get(i).map_or(String::new(), |n| n.raw_text());
                line.strip_prefix(number.as_str())
                    .unwrap_or(line)
                    .to_string()
            })
            .collect();
        Some(Listing::new(first, lines))
    }

    /// The line a source block declares its object on: the `def` or `class` below any
    /// decorators, or the first numbered line. None when the block numbers no lines.
    fn declared(block: Node<'_>) -> Option<String> {
        match Self::listing(block) {
            Some(listing) => Some(listing.declaration().to_string()),
            None => Self::line(block),
        }
    }

    /// The first line a source block numbers, or none when it numbers none.
    fn line(block: Node<'_>) -> Option<String> {
        Self::file(block)?;
        let numbers = block.first(Self::NUMBERS)?;
        let text = numbers
            .attr("data-linenos")
            .map_or_else(|| numbers.text(), String::from);
        let first = text.split_whitespace().next()?;
        first.parse::<u32>().ok().map(|line| line.to_string())
    }
}

impl Parameter {
    /// The implicit `self` a method takes in front of its declared parameters.
    fn receiver() -> Self {
        Parameter {
            name: "self".into(),
            kind: ArgKind::PositionalOrKeyword,
            annotation: None,
            default: None,
        }
    }
}

#[cfg(test)]
#[path = "dialect.test.rs"]
mod tests;
