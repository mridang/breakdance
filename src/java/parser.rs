//! The Java parser: the javadoc JSON dump and the javadoc HTML pages, read into one snapshot.

use super::convert::adapt_types;
use super::dump::Doc;
use super::html;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo};
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;

/// The Java implementation of the language parser contract, accepting javadoc JSON or javadoc HTML.
pub struct JavaParser;

impl LanguageParser for JavaParser {
    /// Java accepts the javadoc JSON dump and the javadoc HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses one JSON dump, or one or more HTML pages, into a Java snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "java has no {format:?} input"
        );
        match (format, inputs) {
            (InputFormat::Json, [one]) => adapt(one),
            (InputFormat::Json, _) => {
                bail!("java takes exactly one input, got {}", inputs.len())
            }
            _ => adapt_html(inputs),
        }
    }
}

/// Convert the raw java tool output (the JsonDoclet dump) into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let doc: Doc = serde_json::from_str(input).context("invalid java api json")?;
    if !doc.format.starts_with("java-api/") {
        bail!("unsupported java api format {:?}", doc.format);
    }
    let source = SourceInfo {
        tool: "javadoc-json-doclet".into(),
        tool_version: None,
        format_version: doc.format.strip_prefix("java-api/").map(str::to_string),
    };
    adapt_types(&doc.types, source)
}

/// Converts the HTML `javadoc -d` writes (one page per class, interface, enum, record and
/// annotation type, plus `constant-values.html`) into the same class records the JSON dump gives,
/// so every rule above applies to both inputs. Pages that are not class pages (package, index,
/// search) are skipped. Decisions, beyond the ones above:
/// - Qualified names come from the page: the package from the `description` meta tag, the name from
///   the heading. A type link is qualified from its `title` (the package) and the file name it points
///   at (`Map.Entry.html`), so `Map<String, Entry>` reads as the JSON dump's `java.util.Map<...>`.
///   Anchors inside a page (member and type-parameter links) keep their text.
/// - Implicit modifiers that javadoc does not print are added where javac's dump has them: an
///   interface's methods are `public` (and `abstract` unless default, static or private), its
///   fields `public static final`, annotation elements `public abstract`, enum constants
///   `public static final`, record components `public`, a nested non-class type `static`, an
///   interface or annotation `abstract` and a record `final`. The sealed flag of an enum with
///   constant bodies is not shown, so it is not set.
/// - Implicit supertypes match the dump: `java.lang.Object`, `java.lang.Enum<T>`, `java.lang.Record`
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
    let (types, has_constants) = html::read(pages)?;
    let source = SourceInfo {
        tool: "javadoc-html".into(),
        tool_version: None,
        format_version: None,
    };
    let mut snap = adapt_types(&types, source)?;
    for s in &mut snap.symbols {
        let omits = html::omits(s, has_constants);
        s.ext.insert("html_omits".into(), json!(omits));
    }
    Ok(snap)
}
