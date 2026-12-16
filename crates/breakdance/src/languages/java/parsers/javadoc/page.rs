//! The pages `javadoc -d` writes, as specs. A class page is its heading and package, the class
//! description and one detail section per member, each read with the same declaration record:
//! the signature's spans and the docs after it. `ClassPage`, `Item` and `Doc` are views that give
//! those values their Java meaning, and `Constants` reads `constant-values.html`.

use crate::base::html::spec::{Field, Member, PageSpec, Read, Record, Section, Value};
use crate::base::html::{Links, Node, collapse_whitespace};
use crate::languages::java::types::{Parameter, Types};
use crate::model::Location;
use std::collections::BTreeMap;

/// The label a `Default:` note keeps in the notes.
const DEFAULT: &str = "Default: ";

/// The elements whose text starts a new line in a docstring.
const BREAKS: &[&str] = &["p", "br", "li", "pre", "div", "dd", "dt"];

/// A declaration: the spans of its type or member signature, and the docs around it.
const ITEM: Record = Record::new(&[
    Field::within("signature", "div.type-signature", Read::Linked),
    Field::within("name", "span.element-name", Read::Linked),
    Field::within(
        "source",
        "span.element-name a[href*='src-html/']",
        Read::Attr("href"),
    ),
    Field::within("modifiers", "span.modifiers", Read::Text),
    Field::within("annotations", "span.annotations", Read::Linked),
    Field::within("type_parameters", "span.type-parameters", Read::Linked),
    Field::within("type", "span.return-type", Read::Linked),
    Field::within("parameters", "span.parameters", Read::Linked),
    Field::within("throws", "span.exceptions", Read::Linked),
    Field::within("heritage", "span.extends-implements", Read::Linked),
    Field::within("terms", "dl.notes dt", Read::Text).many(),
    Field::within("deprecated", ".deprecation-block", Read::With(Doc::notice)).many(),
    Field::within("text", "div.block", Read::Lines(BREAKS)),
    Field::within("notes", "dl.notes", Read::Each(Doc::entries)).many(),
]);

/// A class page: its heading and package, the class description, and the member details, each
/// of the kind its section names. A detail without a signature that names it is not a member.
const CLASS: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("title", "div.header h1", Read::Attr("title")),
        Field::within("package", "meta[name=description]", Read::Attr("content")),
    ]),
    &[
        Section::new("section.class-description", "TYPE", ITEM).requiring("name"),
        Section::new(".constructor-details section.detail", "CONSTRUCTOR", ITEM).requiring("name"),
        Section::new(".method-details section.detail", "METHOD", ITEM).requiring("name"),
        Section::new(".member-details section.detail", "METHOD", ITEM).requiring("name"),
        Section::new(".field-details section.detail", "FIELD", ITEM).requiring("name"),
        Section::new(".constant-details section.detail", "ENUM_CONSTANT", ITEM).requiring("name"),
    ],
)
.recognised_by("div.type-signature")
.requiring(&["title"])
.linking(&JavadocLinks);

/// The constants page: one row per constant, its first cell holding the id and declared type,
/// and its third the value.
const CONSTANTS: PageSpec = PageSpec::new(
    Record::new(&[]),
    &[Section::new(
        "div.summary-table > div.col-first",
        "constant",
        Record::new(&[
            Field::within("id", "code[id]", Read::Attr("id")),
            Field::itself("value", Read::With(Constants::value)),
        ]),
    )
    .requiring("id")],
)
.recognised_by("section.constants-summary");

/// A class, interface, enum, record or annotation type, as its class page declares it.
pub(crate) struct ClassPage {
    /// The kind the heading names, as the snapshot's `ext` spells it, such as `INTERFACE`.
    kind: &'static str,
    /// The package-qualified name, with enclosing types: `demo.Outer.Inner`.
    id: String,
    /// The file the package and the top-level type name give, such as `demo/Outer.java`.
    file: String,
    /// The class description, read as a declaration.
    decl: Member,
    /// The record components, then the member details in page order.
    members: Vec<Member>,
}

impl ClassPage {
    /// Reads one page into the type it declares, or none when it is not a class page.
    pub(crate) fn read(root: Node<'_>) -> Option<Self> {
        let page = CLASS.read(root)?;
        let title = page.own.text("title")?;
        let kind = match title.split(' ').next() {
            Some("Annotation") => "ANNOTATION_TYPE",
            Some("Enum") => "ENUM",
            Some("Record") => "RECORD",
            Some("Interface") => "INTERFACE",
            _ => "CLASS",
        };
        let meta = page.own.text("package").unwrap_or("");
        let package = meta.split_once("package: ").map_or("", |(_, rest)| rest);
        let package = package.split(',').next().unwrap_or("").trim();
        let name = title.split_whitespace().next_back()?;
        let (decls, details): (Vec<Member>, Vec<Member>) =
            page.members.into_iter().partition(|m| m.kind == "TYPE");
        let decl = decls.into_iter().next()?;
        let components = match kind {
            "RECORD" => Self::components(&decl),
            _ => vec![],
        };
        let package = match package {
            "unnamed package" => "",
            _ => package,
        };
        let top = name.split(['.', '<']).next().unwrap_or(name);
        Some(Self {
            kind,
            id: match package {
                "" => name.to_string(),
                _ => format!("{package}.{name}"),
            },
            file: Self::path(&package.replace('.', "/"), top),
            decl,
            members: components.into_iter().chain(details).collect(),
        })
    }

    /// The record components: the list in parentheses after the name in the signature, each a
    /// member with its name and type.
    fn components(decl: &Member) -> Vec<Member> {
        let item = Item(decl);
        let signature = item.field("signature");
        let after = signature.find(item.field("name")).map_or("", |at| {
            signature[at + item.field("name").len()..].trim_start()
        });
        let values =
            |p: Parameter| [("name", p.name), ("type", p.ty)].map(|(k, v)| (k, Value::Text(v)));
        let components = Types::parameters(Types::inside(after)).into_iter();
        components
            .map(|p| Member::new("RECORD_COMPONENT", values(p).into_iter().collect()))
            .collect()
    }

    /// The source file of a top-level type in a package folder: `demo/Outer.java`, or
    /// `Outer.java` in the unnamed package.
    fn path(folder: &str, top: &str) -> String {
        match folder {
            "" => format!("{top}.java"),
            _ => format!("{folder}/{top}.java"),
        }
    }

    /// The kind the heading names, such as `INTERFACE`.
    pub(crate) fn kind(&self) -> &'static str {
        self.kind
    }

    /// Where the type is declared: the place its source link gives, or else the file its package
    /// and top-level type name give, with no line, flagged as derived.
    pub(crate) fn location(&self) -> (Location, bool) {
        let derived = || Location {
            linked: false,
            file: self.file.clone(),
            line: None,
        };
        let linked = self.decl().location();
        let flag = linked.is_none();
        (linked.unwrap_or_else(derived), flag)
    }

    /// Where a member of this type is declared: the place its source link gives, or else the
    /// file of the type, with no line, because the type's line is not the member's. The file is
    /// flagged as derived when the type's is.
    pub(crate) fn member_location(&self, item: Item<'_>) -> (Location, bool) {
        let of_type = || {
            let (location, derived) = self.location();
            let line = None;
            (Location { line, ..location }, derived)
        };
        item.location()
            .map_or_else(of_type, |location| (location, false))
    }

    /// The package-qualified name.
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    /// The class description, read as a declaration.
    pub(crate) fn decl(&self) -> Item<'_> {
        Item(&self.decl)
    }

    /// Whether the notes of the description name an enclosing type.
    pub(crate) fn nested(&self) -> bool {
        let terms = self.decl.values.list("terms");
        terms.iter().any(|term| term.starts_with("Enclosing"))
    }

    /// Whether the type is an interface or an annotation type, whose members are abstract.
    pub(crate) fn is_interface(&self) -> bool {
        matches!(self.kind, "INTERFACE" | "ANNOTATION_TYPE")
    }

    /// The type's modifiers: an interface or annotation is `abstract`, a record `final`, and a
    /// nested type that is not a class `static`.
    pub(crate) fn modifiers(&self) -> Vec<String> {
        let implied = [
            ("abstract", self.is_interface()),
            ("final", self.kind == "RECORD"),
            ("static", self.nested() && self.kind != "CLASS"),
        ];
        Types::modifiers(self.decl().field("modifiers"), &implied)
    }

    /// The superclass, with the implicit `java.lang.Object`, `Enum<T>` or `Record` filled in; the
    /// interfaces the type implements, or extends for an interface; and the permitted subtypes.
    pub(crate) fn heritage(&self) -> (Option<String>, Vec<String>, Vec<String>) {
        let text = self.decl().field("heritage");
        let (body, permits) = text.split_once(" permits ").unwrap_or((text, ""));
        let (extends, implements) = match body.trim().strip_prefix("extends ") {
            Some(rest) => rest.split_once(" implements ").unwrap_or((rest, "")),
            None => ("", body.trim().strip_prefix("implements ").unwrap_or("")),
        };
        let (extends, implements) = (Types::list(extends), Types::list(implements));
        let object = extends.first().cloned();
        let (superclass, interfaces) = match self.kind {
            "INTERFACE" => (None, extends),
            "ANNOTATION_TYPE" => (None, vec!["java.lang.annotation.Annotation".into()]),
            "ENUM" => (Some(format!("java.lang.Enum<{}>", self.id)), implements),
            "RECORD" => (Some("java.lang.Record".into()), implements),
            _ => (object.or(Some("java.lang.Object".into())), implements),
        };
        (superclass, interfaces, Types::list(permits))
    }

    /// The members: the record components, then the details in page order.
    pub(crate) fn members(&self) -> Vec<Item<'_>> {
        self.members.iter().map(Item).collect()
    }

    /// The modifiers of a member of this type: an interface's methods are `public` unless private
    /// or protected, and `abstract` unless default, static or private; its fields and every enum
    /// constant are `public static final`, and a record component is `public`.
    pub(crate) fn member_modifiers(&self, item: Item<'_>) -> Vec<String> {
        let printed = item.field("modifiers");
        let has = |words: &[&str]| printed.split_whitespace().any(|w| words.contains(&w));
        let (kind, interface) = (item.kind(), self.is_interface());
        let method = kind == "METHOD" && interface;
        let constant = kind == "ENUM_CONSTANT" || (kind == "FIELD" && interface);
        let public = method && !has(&["private", "protected"]);
        let implied = [
            ("public", public || constant || kind == "RECORD_COMPONENT"),
            (
                "abstract",
                method && !has(&["default", "static", "private"]),
            ),
            ("static", constant),
            ("final", constant),
        ];
        Types::modifiers(printed, &implied)
    }
}

/// A declaration of a page: the class description, a member detail or a record component.
#[derive(Clone, Copy)]
pub(crate) struct Item<'a>(&'a Member);

impl<'a> Item<'a> {
    /// The text of one of the declaration's fields, empty when it has none.
    fn field(self, name: &str) -> &'a str {
        self.0.values.text(name).unwrap_or("")
    }

    /// The kind its section names, such as `METHOD` or `ENUM_CONSTANT`.
    pub(crate) fn kind(self) -> &'static str {
        self.0.kind
    }

    /// The place the source link on its name gives, which `javadoc -linksource` writes: the
    /// link `src-html/demo/Outer.Inner.html#line-6` is line 6 of `demo/Outer.java`, the file of
    /// the top-level type. None without such a link.
    pub(crate) fn location(self) -> Option<Location> {
        let (_, path) = self.0.values.text("source")?.split_once("src-html/")?;
        let (page, line) = path.split_once("#line-")?;
        let (folder, stem) = page.rsplit_once('/').unwrap_or(("", page));
        let top = stem.strip_suffix(".html")?.split('.').next()?;
        Some(Location {
            linked: false,
            file: ClassPage::path(folder, top),
            line: Some(line.parse().ok()?),
        })
    }

    /// Whether it is a method or a constructor.
    pub(crate) fn is_callable(self) -> bool {
        matches!(self.kind(), "METHOD" | "CONSTRUCTOR")
    }

    /// The name; `<init>` for a constructor.
    pub(crate) fn name(self) -> &'a str {
        match self.kind() {
            "CONSTRUCTOR" => "<init>",
            _ => self.field("name"),
        }
    }

    /// The annotations the signature prints, with their arguments.
    pub(crate) fn annotations(self) -> Vec<String> {
        Types::annotations(self.field("annotations"))
    }

    /// Whether a `Nullable` annotation marks it.
    pub(crate) fn nullable(self) -> bool {
        Types::named(&self.annotations(), "Nullable")
    }

    /// The docs: the description, the deprecation and the notes.
    pub(crate) fn doc(self) -> Doc<'a> {
        Doc(self.0)
    }

    /// The type parameters it declares: a type's after its name, a method's before its result.
    pub(crate) fn type_params(self) -> Vec<(String, Vec<String>)> {
        match self.kind() {
            "TYPE" => Types::type_params(self.field("name")),
            _ => Types::type_params(self.field("type_parameters")),
        }
    }

    /// A method's result type; `void` for a constructor.
    pub(crate) fn result(self) -> Option<String> {
        match self.kind() {
            "CONSTRUCTOR" => Some("void".into()),
            "METHOD" => self.0.values.text("type").map(Types::normalize),
            _ => None,
        }
    }

    /// The declared type of a field, enum constant or record component.
    pub(crate) fn ty(self) -> Option<String> {
        let ty = self.0.values.text("type").map(Types::normalize);
        ty.filter(|_| !self.is_callable())
    }

    /// The parameters, in order.
    pub(crate) fn params(self) -> Vec<Parameter> {
        Types::parameters(Types::inside(self.field("parameters")))
    }

    /// The exception types after `throws`.
    pub(crate) fn throws(self) -> Vec<String> {
        Types::list(self.field("throws"))
    }
}

/// The docs of a declaration: its description, deprecation labels and notes.
#[derive(Clone, Copy)]
pub(crate) struct Doc<'a>(&'a Member);

impl<'a> Doc<'a> {
    /// The text after each deprecation label, which may be empty.
    fn notices(self) -> &'a [String] {
        self.0.values.list("deprecated")
    }

    /// Whether a deprecation label marks the declaration.
    pub(crate) fn deprecated(self) -> bool {
        !self.notices().is_empty()
    }

    /// The text after the last deprecation label, when it has any.
    pub(crate) fn message(self) -> Option<&'a str> {
        let message = self.notices().last().map(String::as_str);
        message.filter(|m| !m.is_empty())
    }

    /// The notes: tag lines, and each annotation element `Default:` value with its label.
    fn notes(self) -> &'a [String] {
        self.0.values.list("notes")
    }

    /// An annotation element's `Default:` value.
    pub(crate) fn default(self) -> Option<String> {
        let mut defaults = self.notes().iter().filter_map(|n| n.strip_prefix(DEFAULT));
        defaults.next_back().map(String::from)
    }

    /// The docs as the raw comment would read: the description, the `@deprecated` line and the
    /// tag lines. `None` when there are none.
    pub(crate) fn comment(self) -> Option<String> {
        let deprecated = self.notices().last();
        let deprecated = deprecated.map(|m| format!("@deprecated {m}").trim_end().to_string());
        let tags = self
            .notes()
            .iter()
            .filter(|n| !n.starts_with(DEFAULT))
            .cloned();
        let text = self.0.values.text("text").map(String::from);
        let lines: Vec<String> = text.into_iter().chain(deprecated).chain(tags).collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }

    /// The message of a labelled deprecation block, without its label; none without a label.
    fn notice(block: Node<'_>) -> Option<String> {
        let label = block.first("span.deprecated-label")?.text();
        let whole = collapse_whitespace(&Read::Lines(BREAKS).of(block, &[], None)?);
        let message = whole.strip_prefix(label.as_str()).unwrap_or(&whole);
        Some(message.trim().to_string())
    }

    /// The entries of a notes list. Each `dd` takes the label of the `dt` before it: javadoc's
    /// labels become tag lines, `Default:` keeps its label, and other labels make no entry.
    fn entries(list: Node<'_>) -> Vec<String> {
        let definitions = list.definitions().into_iter();
        definitions
            .flat_map(|(label, values)| values.into_iter().map(move |dd| (label.clone(), dd)))
            .filter_map(|(label, dd)| {
                let linked = dd.linked_text(&JavadocLinks);
                let body = Types::normalize(&linked);
                let (name, text) = body.split_once(" - ").unwrap_or((body.as_str(), ""));
                let line = match label.as_str() {
                    "Parameters:" => format!("@param {name} {text}"),
                    "Type Parameters:" => format!("@param <{name}> {text}"),
                    "Throws:" => format!("@throws {name} {text}"),
                    "Returns:" => format!("@return {body}"),
                    "Since:" => format!("@since {body}"),
                    "Default:" => {
                        return Some(format!("{DEFAULT}{}", collapse_whitespace(&linked)));
                    }
                    _ => return None,
                };
                Some(line.trim_end().to_string())
            })
            .collect()
    }
}

/// The javadoc link rule: a type link reads as its qualified name, built from the package its
/// `title` names and the file its `href` points at (`Map.Entry.html` gives `java.util.Map.Entry`).
/// Anchors and links without a package keep their shown text.
struct JavadocLinks;

impl Links for JavadocLinks {
    /// The qualified name of a type link, or its shown text when it has no package.
    fn name(&self, link: Node<'_>) -> Option<String> {
        let href = link.attr("href").unwrap_or("");
        let title = link.attr("title").and_then(|t| t.rsplit_once(" in "));
        let package = title.map(|(_, p)| p.trim()).filter(|p| !p.is_empty());
        let file = href.rsplit('/').next().unwrap_or("").strip_suffix(".html");
        let shown = link.text();
        let at = if shown.starts_with('@') { "@" } else { "" };
        Some(match (file.filter(|_| !href.contains('#')), package) {
            (Some(file), Some(package)) => format!("{at}{package}.{file}"),
            _ => shown,
        })
    }
}

/// The constant values of a build, from `constant-values.html`, keyed by `pkg.Type.NAME`.
pub(crate) struct Constants(BTreeMap<String, String>);

impl Constants {
    /// The constants of every constants page among the pages, or none when no page is one. A
    /// constant listed twice keeps the value of the later page.
    pub(crate) fn read(roots: &[Node<'_>]) -> Option<Self> {
        let pages: Vec<_> = roots.iter().filter_map(|r| CONSTANTS.read(*r)).collect();
        let rows = pages.iter().flat_map(|p| &p.members).map(|row| &row.values);
        let rows = rows.filter_map(|v| Some((v.text("id")?.into(), v.text("value")?.into())));
        (!pages.is_empty()).then(|| Self(rows.collect()))
    }

    /// The value of the constant `pkg.Type.NAME`, when a constants page lists it.
    pub(crate) fn get(&self, id: &str) -> Option<&str> {
        self.0.get(id).map(String::as_str)
    }

    /// The value of a row, read from its first cell: the type is the last word of the first cell,
    /// and the value is the cell two after it.
    fn value(first: Node<'_>) -> Option<String> {
        let text = first.text();
        let ty = text.split(' ').next_back().unwrap_or("");
        Some(Self::literal(ty, &first.next_siblings().get(1)?.text()))
    }

    /// The value as the snapshot spells it, with the source literal undone: `"a\nb"` reads as the
    /// two-line text, `10L` as `10`, `1.5f` as `1.5` and `'c'` as `c`.
    pub(crate) fn literal(ty: &str, raw: &str) -> String {
        let quoted = |q: char| raw.len() >= 2 && raw.starts_with(q) && raw.ends_with(q);
        match ty {
            "String" if quoted('"') => raw[1..raw.len() - 1]
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\"),
            "long" => raw.strip_suffix(['L', 'l']).unwrap_or(raw).to_string(),
            "float" => raw.strip_suffix(['f', 'F']).unwrap_or(raw).to_string(),
            "char" if raw.len() == 3 && quoted('\'') => raw[1..2].to_string(),
            _ => raw.to_string(),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
