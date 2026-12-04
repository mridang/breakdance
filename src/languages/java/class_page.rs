//! One class page of `javadoc -d`, read top to bottom into the type it declares: the heading gives
//! the kind, package and simple name; the notes of the description say whether the type is nested;
//! the type signature gives the modifiers, annotations, supertypes and, for a record, the
//! components;
//! the description gives the type's docs; and each `section.detail` gives one member.

use super::constants_page::Constants;
use super::model::{Member, MemberKind, Modifier, Nesting, Parameter, Type, TypeKind};
use super::signature::{
    Heritage, member_modifiers, normalize, parameters, parenthesised, split_outside,
    take_annotations, type_modifiers, type_parameters_of_name,
};
use crate::base::html::{Links, Node, collapse_whitespace};
use scraper::Node as DomNode;

/// The head of a class page: the `title` attribute of its heading.
const HEADING: &str = "div.header h1";
/// The `description` meta tag, whose content names the package.
const PACKAGE_META: &str = "meta[name=description]";
/// The type signature block that declares the type.
const TYPE_SIGNATURE: &str = "div.type-signature";
/// The class description section, which holds the type's docs and notes.
const DESCRIPTION: &str = "section.class-description";
/// A note label naming the enclosing type of a nested type.
const ENCLOSING: &str = "dl.notes dt";
/// One member's detail section.
const DETAIL: &str = "section.detail";
/// The name element of a signature.
const NAME: &str = "span.element-name";
/// The modifier words of a signature.
const MODIFIERS: &str = "span.modifiers";
/// The annotations a signature prints.
const ANNOTATIONS: &str = "span.annotations";
/// The `extends` and `implements` text of a type signature.
const HERITAGE: &str = "span.extends-implements";
/// A member's signature block.
const MEMBER_SIGNATURE: &str = "div.member-signature";
/// The type parameters a signature declares.
const TYPE_PARAMETERS: &str = "span.type-parameters";
/// The result type a member signature prints.
const RETURN_TYPE: &str = "span.return-type";
/// The parenthesised parameter list a member signature prints.
const PARAMETERS: &str = "span.parameters";
/// The exception types after `throws`.
const EXCEPTIONS: &str = "span.exceptions";
/// The description and deprecation blocks of a section.
const DOC_BLOCKS: &str = "div.block, div.deprecation-block";
/// The label that marks a deprecated declaration.
const DEPRECATED: &str = "span.deprecated-label";
/// The definition lists of notes: parameters, returns, throws, since and default values.
const NOTES: &str = "dl.notes";

/// Reads one class page into the type it declares. Returns `None` when the page has no type
/// signature, no titled heading or no name, which is how the other pages of `javadoc -d` are
/// skipped.
pub(crate) fn read(root: Node<'_>, consts: &Constants) -> Option<Type> {
    let signature = root.first(TYPE_SIGNATURE)?;
    let (kind, qualified_name) = heading(root)?;
    let name = signature.first(NAME)?;
    let scope = root.first(DESCRIPTION).unwrap_or(root);
    let nesting = nesting_of(scope);
    let docs = docs_of(scope);
    let heritage = Heritage::read(&heritage_text(signature), kind, &qualified_name);
    let owner = Owner {
        kind,
        qualified_name: &qualified_name,
    };
    let name_text = collapse_whitespace(&name.linked_text(&JavadocLinks));
    let members = read_members(root, signature, name, &owner, consts);
    Some(Type {
        kind,
        qualified_name,
        nesting,
        modifiers: type_modifiers(
            &text_of(signature, MODIFIERS),
            kind,
            nesting == Nesting::Member,
        ),
        annotations: annotations_of(signature),
        deprecated: docs.deprecated,
        doc: docs.comment(),
        type_parameters: type_parameters_of_name(&name_text),
        superclass: heritage.superclass,
        interfaces: heritage.interfaces,
        permits: heritage.permits,
        members,
    })
}

/// The kind a heading's title names, and the package-qualified name: the package from the page's
/// `description` meta tag, and the simple name, the last word of the title. `None` when the page
/// has no titled heading.
fn heading(root: Node<'_>) -> Option<(TypeKind, String)> {
    let title = root.first(HEADING)?.attr("title")?;
    let simple_name = title.split_whitespace().next_back()?;
    let qualified_name = match package_of(root) {
        "" => simple_name.to_string(),
        package => format!("{package}.{simple_name}"),
    };
    Some((TypeKind::from_title(title), qualified_name))
}

/// The package named in the page's `description` meta tag, or empty for the unnamed package.
fn package_of(root: Node<'_>) -> &str {
    root.first(PACKAGE_META)
        .and_then(|meta| meta.attr("content"))
        .and_then(|content| content.split_once("package: "))
        .and_then(|(_, rest)| rest.split(',').next())
        .map(str::trim)
        .filter(|package| !package.is_empty() && *package != "unnamed package")
        .unwrap_or_default()
}

/// A type is nested when the notes of its description name an enclosing type.
fn nesting_of(scope: Node<'_>) -> Nesting {
    match scope
        .all(ENCLOSING)
        .iter()
        .any(|dt| dt.text().starts_with("Enclosing"))
    {
        true => Nesting::Member,
        false => Nesting::TopLevel,
    }
}

/// The collapsed text of the first element matching the selector, or empty when none matches.
fn text_of(node: Node<'_>, css: &str) -> String {
    node.first(css).map(Node::text).unwrap_or_default()
}

/// The `extends`, `implements` and `permits` text the type signature prints.
fn heritage_text(signature: Node<'_>) -> String {
    signature
        .first(HERITAGE)
        .map(|heritage| collapse_whitespace(&heritage.linked_text(&JavadocLinks)))
        .unwrap_or_default()
}

/// The annotations a signature prints before its declaration, with their arguments.
fn annotations_of(node: Node<'_>) -> Vec<String> {
    node.first(ANNOTATIONS)
        .map(|annotations| {
            take_annotations(&collapse_whitespace(
                &annotations.linked_text(&JavadocLinks),
            ))
            .0
        })
        .unwrap_or_default()
}

/// The type a member belongs to: its kind decides the implicit modifiers of its members, and its
/// qualified name keys the constants of its fields.
struct Owner<'a> {
    /// The kind of the type.
    kind: TypeKind,
    /// The package-qualified name of the type.
    qualified_name: &'a str,
}

/// The record components, then every member detail in document order.
fn read_members(
    root: Node<'_>,
    signature: Node<'_>,
    name: Node<'_>,
    owner: &Owner<'_>,
    consts: &Constants,
) -> Vec<Member> {
    let components = match owner.kind {
        TypeKind::Record => record_components(signature, name),
        _ => Vec::new(),
    };
    let details = root
        .all(DETAIL)
        .into_iter()
        .filter_map(|detail| member(detail, owner, consts));
    components.into_iter().chain(details).collect()
}

/// The record components: the parenthesised list after the name in the signature, each read as a
/// public member of its declared type.
fn record_components(signature: Node<'_>, name: Node<'_>) -> Vec<Member> {
    let whole = collapse_whitespace(&signature.linked_text(&JavadocLinks));
    let name = collapse_whitespace(&name.linked_text(&JavadocLinks));
    let inner = whole
        .find(&name)
        .and_then(|at| parenthesised(whole[at + name.len()..].trim_start()));
    let components = inner.map(|list| parameters(list).0).unwrap_or_default();
    components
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

/// One `section.detail` as a member. Its kind comes from the section it sits in. `None` when that
/// section is not a member section, or the detail has no signature.
fn member(detail: Node<'_>, owner: &Owner<'_>, consts: &Constants) -> Option<Member> {
    let kind = member_kind_of(detail)?;
    let signature = detail.first(MEMBER_SIGNATURE)?;
    let name = text_of(signature, NAME);
    let docs = docs_of(detail);
    let (params, var_args) = parameters_of(signature);
    let constant_value = match kind {
        MemberKind::Field => consts
            .get(&format!("{}.{name}", owner.qualified_name))
            .map(|constant| constant.literal()),
        _ => None,
    };
    let return_type = signature
        .first(RETURN_TYPE)
        .map(|result| normalize(&result.linked_text(&JavadocLinks)));
    let (name, return_type, ty) = match kind {
        MemberKind::Constructor => ("<init>".to_string(), Some("void".to_string()), None),
        MemberKind::Method => (name, return_type, None),
        _ => (name, None, return_type),
    };
    Some(Member {
        kind,
        name,
        modifiers: member_modifiers(
            &text_of(signature, MODIFIERS),
            kind,
            owner.kind.is_interface(),
        ),
        annotations: annotations_of(signature),
        deprecated: docs.deprecated,
        doc: docs.comment(),
        type_parameters: signature
            .first(TYPE_PARAMETERS)
            .map(|found| {
                type_parameters_of_name(&collapse_whitespace(&found.linked_text(&JavadocLinks)))
            })
            .unwrap_or_default(),
        return_type,
        var_args,
        default_value: docs.default,
        parameters: params,
        throws: throws_of(signature),
        ty,
        constant_value,
    })
}

/// The kind of member a detail section holds, from the nearest enclosing `section` element.
fn member_kind_of(detail: Node<'_>) -> Option<MemberKind> {
    let section = detail
        .ancestors()
        .into_iter()
        .find(|element| element.tag() == "section")?;
    if section.has_class("constructor-details") {
        Some(MemberKind::Constructor)
    } else if section.has_class("method-details") || section.has_class("member-details") {
        Some(MemberKind::Method)
    } else if section.has_class("field-details") {
        Some(MemberKind::Field)
    } else if section.has_class("constant-details") {
        Some(MemberKind::EnumConstant)
    } else {
        None
    }
}

/// The parameters a member signature prints, and whether the last one is variadic.
fn parameters_of(signature: Node<'_>) -> (Vec<Parameter>, bool) {
    signature
        .first(PARAMETERS)
        .map(|list| {
            let text = collapse_whitespace(&list.linked_text(&JavadocLinks));
            let inner = text
                .strip_prefix('(')
                .and_then(|rest| rest.strip_suffix(')'))
                .unwrap_or(text.as_str());
            parameters(inner)
        })
        .unwrap_or_default()
}

/// The exception types a member signature prints after `throws`.
fn throws_of(signature: Node<'_>) -> Vec<String> {
    signature
        .first(EXCEPTIONS)
        .map(|exceptions| {
            split_outside(
                &collapse_whitespace(&exceptions.linked_text(&JavadocLinks)),
                ',',
            )
            .iter()
            .map(|exception| normalize(exception))
            .collect()
        })
        .unwrap_or_default()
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

/// What a declaration's own section says: its deprecation, description, notes and default value.
struct Docs {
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

impl Docs {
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

/// The docs of a section, read from its description blocks, deprecation labels and notes.
fn docs_of(scope: Node<'_>) -> Docs {
    let blocks = scope.all(DOC_BLOCKS);
    let labelled: Vec<Node<'_>> = blocks
        .iter()
        .copied()
        .filter(|block| block.first(DEPRECATED).is_some())
        .collect();
    let notes: Vec<Note> = scope.all(NOTES).into_iter().flat_map(notes_of).collect();
    Docs {
        deprecated: !labelled.is_empty(),
        message: labelled.last().map(|block| deprecation_message(*block)),
        text: blocks
            .iter()
            .find(|block| block.first(DEPRECATED).is_none())
            .map(|block| block_text(*block)),
        notes: notes.iter().filter_map(Note::tag).collect(),
        default: notes.iter().rev().find_map(Note::default_value),
    }
}

/// The message after the deprecation label of a block, with the label removed.
fn deprecation_message(block: Node<'_>) -> String {
    let whole = collapse_whitespace(&block_text(block));
    let label = text_of(block, DEPRECATED);
    whole
        .strip_prefix(label.as_str())
        .unwrap_or(whole.as_str())
        .trim()
        .to_string()
}

/// The text of a description block, with its paragraphs on their own lines. Each line is
/// collapsed, and empty lines are dropped.
fn block_text(block: Node<'_>) -> String {
    /// The elements whose text starts a new line.
    const BREAKS: [&str; 7] = ["p", "br", "li", "pre", "div", "dd", "dt"];
    block
        .0
        .descendants()
        .map(|node| match node.value() {
            DomNode::Text(text) => text.to_string(),
            DomNode::Element(element) if BREAKS.contains(&element.name()) => "\n".to_string(),
            _ => String::new(),
        })
        .collect::<String>()
        .split('\n')
        .map(collapse_whitespace)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// One entry of a notes list: a tag line the docs carry, or the value of a `Default:` label.
enum Note {
    /// A tag line, such as `@param name description`.
    Tag(String),
    /// The default value of an annotation element.
    Default(String),
}

impl Note {
    /// The tag line, when the entry is one.
    fn tag(&self) -> Option<String> {
        match self {
            Note::Tag(line) => Some(line.clone()),
            Note::Default(_) => None,
        }
    }

    /// The default value, when the entry is one.
    fn default_value(&self) -> Option<String> {
        match self {
            Note::Default(value) => Some(value.clone()),
            Note::Tag(_) => None,
        }
    }
}

/// The entries of one definition list. Each `dd` takes its label from the `dt` before it, which is
/// the term the core `definitions` groups it under; `dd`s before the first term have no label and
/// make no entry.
fn notes_of(list: Node<'_>) -> Vec<Note> {
    list.definitions()
        .into_iter()
        .flat_map(|(label, values)| values.into_iter().filter_map(move |dd| note(&label, dd)))
        .collect()
}

/// The entry a `dd` makes under its label. Javadoc's labels become tag lines, `Default:` becomes
/// the value, and any other label makes no entry.
fn note(label: &str, dd: Node<'_>) -> Option<Note> {
    let body = normalize(&dd.linked_text(&JavadocLinks));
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

#[cfg(test)]
#[path = "class_page.test.rs"]
mod tests;
