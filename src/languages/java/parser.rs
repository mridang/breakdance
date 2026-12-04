//! The Java parser: the javadoc HTML pages, read into one snapshot.

use super::class_page::ClassPage;
use super::constants_page::Constants;
use super::convert::Model;
use super::ext::Omits;
use super::model::Type;
use crate::adapters::InputFormat;
use crate::base::html::{Node, Page};
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo};
use anyhow::{Result, bail, ensure};

/// The Java implementation of the language parser contract, accepting javadoc HTML.
pub struct JavaParser;

impl LanguageParser for JavaParser {
    /// Java accepts the javadoc HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Java snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "java has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Converts the HTML `javadoc -d` writes (one page per class, interface, enum, record and
/// annotation type, plus `constant-values.html`) into class records, then into a snapshot. Pages
/// that are not class pages (package, index,
/// search) are skipped. Decisions:
/// - Qualified names come from the page: the package from the `description` meta tag, the name from
///   the heading. A type link is qualified from its `title` (the package) and the file name it
///   points at (`Map.Entry.html`), so `Map<String, Entry>` reads as the JSON dump's
///   `java.util.Map<...>`.
///   Anchors inside a page (member and type-parameter links) keep their text.
/// - Implicit modifiers that javadoc does not print are added where javac's dump has them: an
///   interface's methods are `public` (and `abstract` unless default, static or private), its
///   fields `public static final`, annotation elements `public abstract`, enum constants
///   `public static final`, record components `public`, a nested non-class type `static`, an
///   interface or annotation `abstract` and a record `final`. The sealed flag of an enum with
///   constant bodies is not shown, so it is not set.
/// - Implicit supertypes match the dump: `java.lang.Object`, `java.lang.Enum<T>`,
/// `java.lang.Record`
///   and `java.lang.annotation.Annotation`.
/// - Constant values come from `constant-values.html` when it is among the inputs, with the
///   literal's javadoc spelling undone (`"x"` to `x`, `10L` to `10`). Without that page a static
///   final field is a plain field, and `html_omits` says so.
/// - Docs are the rendered text: the description, `@deprecated` from the deprecation comment, and
///   `@param`, `@return`, `@throws`, `@since` and annotation `Default:` values from the notes. Tags
///   javadoc does not render are not recovered.
/// - Annotations are the ones javadoc prints in the signature (documented annotation types), and
///   parameter annotations are not printed, so they are missing.
/// - Every symbol carries `ext["html_omits"]`, the things this input cannot give for it:
///   `internal_tags` (`@hidden` and `@internal` are not rendered), `undocumented_annotations`,
///   `param_annotations` (methods with parameters), `enum_sealed`, `constant_values` (a static
///   final field and no `constant-values.html` in the input) and `unlinked_type` (a type printed by
///   its simple name because javadoc did not link it, so its package is unknown).
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let parsed: Vec<Page> = pages.iter().map(|page| Page::parse(page)).collect();
    let roots: Vec<Node<'_>> = parsed.iter().map(|page| Node(page.root())).collect();
    let constants = Constants::read(&roots);
    let has_constants = constants.is_some();
    let consts = constants.unwrap_or_default();
    let types: Vec<Type> = roots
        .iter()
        .filter_map(|root| ClassPage::read(*root, &consts))
        .collect();
    if types.is_empty() {
        bail!("no javadoc class pages in the java HTML input");
    }
    let source = SourceInfo {
        tool: "javadoc-html".into(),
        tool_version: None,
        format_version: None,
    };
    let snapshot = Model::new(&types).snapshot(source);
    Ok(Snapshot {
        symbols: snapshot
            .symbols
            .into_iter()
            .map(|s| Omits { has_constants }.apply(s))
            .collect(),
        ..snapshot
    })
}
