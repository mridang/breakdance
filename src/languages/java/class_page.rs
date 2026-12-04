//! One class page of `javadoc -d`, read into the type it declares. The page spec names the
//! selectors and what each one reads; the methods here turn those values into the model: the
//! heading gives the kind and name, the signature gives the modifiers, supertypes and record
//! components, the description gives the type's docs, and each member section gives one member.

use super::constants_page::Constants;
use super::model::{Member, MemberKind, Modifier, Nesting, Parameter, Type, TypeKind};
use super::signature::{Heritage, Text};
use crate::base::html::spec::{
    Field, Member as SpecMember, PageSpec, Read, Record, Section, Values,
};
use crate::base::html::{Links, Node, collapse_whitespace};

/// The type signature block that declares the type.
const SIGNATURE: &str = "div.type-signature";
/// A member's signature block.
const MEMBER_SIGNATURE: &str = "div.member-signature";
/// The elements whose text starts a new line in a docstring.
const BREAKS: &[&str] = &["p", "br", "li", "pre", "div", "dd", "dt"];
/// The links of a page, named by the package their titles give.
const LINKS: &'static dyn Links = &JavadocLinks;

/// The fields of a class page, read from the whole page: the heading, the type signature and the
/// class description's docs and notes.
const OWN: Record = Record::new(&[
    Field::within("title", "div.header h1", Read::Attr("title")),
    Field::within("package", "meta[name=description]", Read::Attr("content")),
    Field::within("name", "div.type-signature span.element-name", Read::Linked),
    Field::within("signature", SIGNATURE, Read::Linked),
    Field::within("modifiers", "div.type-signature span.modifiers", Read::Text),
    Field::within(
        "annotations",
        "div.type-signature span.annotations",
        Read::Linked,
    ),
    Field::within(
        "heritage",
        "div.type-signature span.extends-implements",
        Read::Linked,
    ),
    Field::within(
        "enclosing",
        "section.class-description dl.notes dt",
        Read::Text,
    )
    .many(),
    Field::within(
        "deprecations",
        "section.class-description div.deprecation-block",
        Read::With(DeprecationBlock::message),
    )
    .many(),
    Field::within(
        "text",
        "section.class-description div.block",
        Read::Lines(BREAKS),
    ),
    Field::within(
        "notes",
        "section.class-description dl.notes",
        Read::With(NoteList::tags),
    )
    .many(),
]);

/// The fields of one member, read from its `section.detail`: its signature, and its own docs.
const MEMBER: Record = Record::new(&[
    Field::within("signature", MEMBER_SIGNATURE, Read::Text),
    Field::within("name", "div.member-signature span.element-name", Read::Text),
    Field::within(
        "modifiers",
        "div.member-signature span.modifiers",
        Read::Text,
    ),
    Field::within(
        "annotations",
        "div.member-signature span.annotations",
        Read::Linked,
    ),
    Field::within(
        "type_parameters",
        "div.member-signature span.type-parameters",
        Read::Linked,
    ),
    Field::within(
        "return_type",
        "div.member-signature span.return-type",
        Read::Linked,
    ),
    Field::within(
        "parameters",
        "div.member-signature span.parameters",
        Read::Linked,
    ),
    Field::within(
        "throws",
        "div.member-signature span.exceptions",
        Read::Linked,
    ),
    Field::within(
        "deprecations",
        "div.deprecation-block",
        Read::With(DeprecationBlock::message),
    )
    .many(),
    Field::within("text", "div.block", Read::Lines(BREAKS)),
    Field::within("notes", "dl.notes", Read::With(NoteList::tags)).many(),
    Field::within("defaults", "dl.notes", Read::With(NoteList::defaults)).many(),
]);

/// The member sections of a class page. Each `section.detail` is a member of the kind its section
/// names; a detail without a member signature is not a member.
const SECTIONS: &[Section] = &[
    Section::new(
        "section.constructor-details section.detail",
        "constructor",
        MEMBER,
    )
    .requiring("signature"),
    Section::new("section.method-details section.detail", "method", MEMBER).requiring("signature"),
    Section::new("section.member-details section.detail", "method", MEMBER).requiring("signature"),
    Section::new("section.field-details section.detail", "field", MEMBER).requiring("signature"),
    Section::new(
        "section.constant-details section.detail",
        "constant",
        MEMBER,
    )
    .requiring("signature"),
];

/// The spec of a class page: a page with a type signature, and with a heading and a name.
const PAGE: PageSpec = PageSpec::new(OWN, SECTIONS)
    .recognised_by(SIGNATURE)
    .requiring(&["title", "name"])
    .linking(LINKS);

/// Reads class pages into the types they declare.
pub(crate) struct ClassPage;

impl ClassPage {
    /// Reads one class page into the type it declares. Returns `None` when the page has no type
    /// signature, no titled heading or no name, which is how the other pages of `javadoc -d` are
    /// skipped.
    pub(crate) fn read(root: Node<'_>, consts: &Constants) -> Option<Type> {
        let page = PAGE.read(root)?;
        let own = &page.own;
        let (kind, qualified_name) = Self::heading(own)?;
        let nesting = Self::nesting_of(own);
        let docs = Comment::from_values(own);
        let heritage = Heritage::read(
            own.text("heritage").unwrap_or_default(),
            kind,
            &qualified_name,
        );
        let owner = Owner {
            kind,
            qualified_name: &qualified_name,
        };
        let components = match kind {
            TypeKind::Record => Self::components(own),
            _ => Vec::new(),
        };
        let members = components.into_iter().chain(
            page.members
                .iter()
                .map(|member| Self::member(member, &owner, consts)),
        );
        Some(Type {
            kind,
            qualified_name: qualified_name.clone(),
            nesting,
            modifiers: Text::type_modifiers(
                own.text("modifiers").unwrap_or_default(),
                kind,
                nesting == Nesting::Member,
            ),
            annotations: Text::take_annotations(own.text("annotations").unwrap_or_default()).0,
            deprecated: docs.deprecated,
            doc: docs.comment(),
            type_parameters: Text::type_parameters_of_name(own.text("name").unwrap_or_default()),
            superclass: heritage.superclass,
            interfaces: heritage.interfaces,
            permits: heritage.permits,
            members: members.collect(),
        })
    }

    /// The kind a heading's title names, and the package-qualified name: the package from the
    /// page's `description` meta tag, and the simple name, the last word of the title. `None` when
    /// the page has no titled heading.
    fn heading(own: &Values) -> Option<(TypeKind, String)> {
        let title = own.text("title")?;
        let simple_name = title.split_whitespace().next_back()?;
        let qualified_name = match Self::package_of(own.text("package")) {
            package if package.is_empty() => simple_name.to_string(),
            package => format!("{package}.{simple_name}"),
        };
        Some((TypeKind::from_title(title), qualified_name))
    }

    /// The package named in the `description` meta tag's content, or empty for the unnamed
    /// package.
    fn package_of(content: Option<&str>) -> String {
        content
            .and_then(|content| content.split_once("package: "))
            .and_then(|(_, rest)| rest.split(',').next())
            .map(str::trim)
            .filter(|package| !package.is_empty() && *package != "unnamed package")
            .unwrap_or_default()
            .to_string()
    }

    /// A type is nested when the notes of its description name an enclosing type.
    fn nesting_of(own: &Values) -> Nesting {
        match own
            .list("enclosing")
            .iter()
            .any(|label| label.starts_with("Enclosing"))
        {
            true => Nesting::Member,
            false => Nesting::TopLevel,
        }
    }

    /// The record components: the parenthesised list after the name in the signature, each read as
    /// a public member of its declared type.
    fn components(own: &Values) -> Vec<Member> {
        let whole = own.text("signature").unwrap_or_default();
        let name = own.text("name").unwrap_or_default();
        let inner = whole
            .find(name)
            .and_then(|at| Text::parenthesised(whole[at + name.len()..].trim_start()));
        inner
            .map(|list| Text::parameters(list).0)
            .unwrap_or_default()
            .into_iter()
            .map(|component| Member {
                kind: MemberKind::RecordComponent,
                name: component.name,
                modifiers: vec![Modifier::Public],
                ty: Some(component.ty),
                ..Member::default()
            })
            .collect()
    }

    /// One member from its spec values. The kind comes from the section it sits in, and a
    /// constructor takes the name `<init>` and the result `void`.
    fn member(member: &SpecMember, owner: &Owner<'_>, consts: &Constants) -> Member {
        let values = &member.values;
        let kind = match member.kind {
            "constructor" => MemberKind::Constructor,
            "method" => MemberKind::Method,
            "field" => MemberKind::Field,
            _ => MemberKind::EnumConstant,
        };
        let docs = Comment::from_values(values);
        let name = values.text("name").unwrap_or_default().to_string();
        let return_type = values.text("return_type").map(Text::normalize);
        let (name, return_type, ty) = match kind {
            MemberKind::Constructor => ("<init>".to_string(), Some("void".to_string()), None),
            MemberKind::Method => (name, return_type, None),
            _ => (name, None, return_type),
        };
        let (parameters, var_args) = Self::parameters(values.text("parameters"));
        let constant_value = match kind {
            MemberKind::Field => consts
                .get(&format!("{}.{name}", owner.qualified_name))
                .map(|constant| constant.literal()),
            _ => None,
        };
        Member {
            kind,
            name,
            modifiers: Text::member_modifiers(
                values.text("modifiers").unwrap_or_default(),
                kind,
                owner.kind.is_interface(),
            ),
            annotations: Text::take_annotations(values.text("annotations").unwrap_or_default()).0,
            deprecated: docs.deprecated,
            doc: docs.comment(),
            type_parameters: Text::type_parameters_of_name(
                values.text("type_parameters").unwrap_or_default(),
            ),
            return_type,
            var_args,
            default_value: docs.default,
            parameters,
            throws: Self::throws(values.text("throws")),
            ty,
            constant_value,
        }
    }

    /// The parameters a member signature prints, and whether the last one is variadic.
    fn parameters(list: Option<&str>) -> (Vec<Parameter>, bool) {
        let text = list.unwrap_or_default();
        let inner = text
            .strip_prefix('(')
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or(text);
        Text::parameters(inner)
    }

    /// The exception types a member signature prints after `throws`.
    fn throws(list: Option<&str>) -> Vec<String> {
        Text::split_outside(list.unwrap_or_default(), ',')
            .iter()
            .map(|exception| Text::normalize(exception))
            .collect()
    }
}

/// The type a member belongs to: its kind decides the implicit modifiers of its members, and its
/// qualified name keys the constants of its fields.
struct Owner<'a> {
    /// The kind of the type.
    kind: TypeKind,
    /// The package-qualified name of the type.
    qualified_name: &'a str,
}

/// The docs of a declaration, read from its description blocks, deprecation labels and notes.
struct Comment {
    /// Whether a deprecation label marks the declaration.
    deprecated: bool,
    /// The text after the last deprecation label, which may be empty.
    message: Option<String>,
    /// The first description block that carries no deprecation label.
    text: Option<String>,
    /// The tag lines the notes render: `@param`, `@return`, `@throws` and `@since`.
    notes: Vec<String>,
    /// The value of the last `Default:` note.
    default: Option<String>,
}

impl Comment {
    /// The docs a section's spec values hold.
    fn from_values(values: &Values) -> Self {
        let deprecations = values.list("deprecations");
        let lines = |field: &str| -> Vec<String> {
            values
                .list(field)
                .iter()
                .flat_map(|entry| entry.split('\n'))
                .map(String::from)
                .collect()
        };
        Self {
            deprecated: !deprecations.is_empty(),
            message: deprecations.last().cloned(),
            text: values.text("text").map(String::from),
            notes: lines("notes"),
            default: lines("defaults").pop(),
        }
    }

    /// The docs as the raw comment would show them: the description, the `@deprecated` line and the
    /// tag lines. `None` when there are none.
    fn comment(&self) -> Option<String> {
        let deprecated = self.message.as_ref().map(|message| {
            if message.is_empty() {
                "@deprecated".to_string()
            } else {
                format!("@deprecated {message}")
            }
        });
        let lines: Vec<String> = self
            .text
            .iter()
            .cloned()
            .chain(deprecated)
            .chain(self.notes.iter().cloned())
            .collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

/// A deprecation block: the message after its label, read when the block carries a label.
struct DeprecationBlock;

impl DeprecationBlock {
    /// The message of a labelled deprecation block, with the label removed. `None` when the block
    /// has no label.
    fn message(block: Node<'_>) -> Option<String> {
        let label = block.first(DEPRECATED)?.text();
        let whole =
            collapse_whitespace(&Read::Lines(BREAKS).of(block, &[], None).unwrap_or_default());
        Some(
            whole
                .strip_prefix(label.as_str())
                .unwrap_or(whole.as_str())
                .trim()
                .to_string(),
        )
    }
}

/// The label that marks a deprecated declaration.
const DEPRECATED: &str = "span.deprecated-label";

/// One entry of a notes list: a tag line the docs carry, or the value of a `Default:` label.
enum Note {
    /// A tag line, such as `@param name description`.
    Tag(String),
    /// The default value of an annotation element.
    Default(String),
}

impl Note {
    /// The entry a `dd` makes under its label. Javadoc's labels become tag lines, `Default:`
    /// becomes the value, and any other label makes no entry.
    fn of(label: &str, dd: Node<'_>) -> Option<Note> {
        let body = Text::normalize(&dd.linked_text(&JavadocLinks));
        let (name, description) = body.split_once(" - ").unwrap_or((body.as_str(), ""));
        let tag = |line: String| Note::Tag(line.trim_end().to_string());
        match label {
            "Parameters:" => Some(tag(format!("@param {name} {description}"))),
            "Type Parameters:" => Some(tag(format!("@param <{name}> {description}"))),
            "Throws:" => Some(tag(format!("@throws {name} {description}"))),
            "Returns:" => Some(tag(format!("@return {body}"))),
            "Since:" => Some(tag(format!("@since {body}"))),
            "Default:" => Some(Note::Default(collapse_whitespace(
                &dd.linked_text(&JavadocLinks),
            ))),
            _ => None,
        }
    }
}

/// The notes of one definition list, read as the spec's fields: tag lines or default values.
struct NoteList;

impl NoteList {
    /// The entries of one definition list. Each `dd` takes its label from the `dt` before it,
    /// which is the term the core `definitions` groups it under; `dd`s before the first term have
    /// no label and make no entry.
    fn entries(list: Node<'_>) -> Vec<Note> {
        list.definitions()
            .into_iter()
            .flat_map(|(label, values)| {
                values
                    .into_iter()
                    .filter_map(move |dd| Note::of(&label, dd))
            })
            .collect()
    }

    /// The tag lines of a definition list, one per line, or none when it has no tag.
    fn tags(list: Node<'_>) -> Option<String> {
        Self::joined(
            Self::entries(list)
                .into_iter()
                .filter_map(|entry| match entry {
                    Note::Tag(line) => Some(line),
                    Note::Default(_) => None,
                }),
        )
    }

    /// The default values of a definition list, one per line, or none when it has no default.
    fn defaults(list: Node<'_>) -> Option<String> {
        Self::joined(
            Self::entries(list)
                .into_iter()
                .filter_map(|entry| match entry {
                    Note::Default(value) => Some(value),
                    Note::Tag(_) => None,
                }),
        )
    }

    /// The lines joined with newlines, or none when there are no lines.
    fn joined(lines: impl Iterator<Item = String>) -> Option<String> {
        let lines: Vec<String> = lines.collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

/// The javadoc link rule: a type link reads as its qualified name, built from the package its
/// `title` names and the file its `href` points at (`Map.Entry.html` gives `java.util.Map.Entry`).
/// Anchors and links without a package keep their shown text, whitespace collapsed.
struct JavadocLinks;

impl Links for JavadocLinks {
    /// The qualified name of a type link, or its collapsed shown text when it has no package.
    fn name(&self, link: Node<'_>) -> Option<String> {
        let shown = link.text();
        let href = link.attr("href").unwrap_or("");
        let package = link
            .attr("title")
            .and_then(|title| title.rsplit_once(" in "))
            .map(|(_, package)| package.trim())
            .filter(|package| !package.is_empty());
        let stem = href
            .rsplit('/')
            .next()
            .and_then(|file| file.strip_suffix(".html"))
            .filter(|_| !href.is_empty() && !href.contains('#'));
        let at = if shown.starts_with('@') { "@" } else { "" };
        Some(match (stem, package) {
            (Some(stem), Some(package)) => format!("{at}{package}.{stem}"),
            _ => shown,
        })
    }
}

#[cfg(test)]
#[path = "class_page.test.rs"]
mod tests;
