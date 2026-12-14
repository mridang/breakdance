//! The STRUCT_TAG_NAME_CHANGED rule: a public Go struct field changed the `json` or `yaml` name it
//! is read and written under.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// The struct tag keys whose names are wire names: `encoding/json` and the YAML packages read them.
const KEYS: [&str; 2] = ["json", "yaml"];

/// Breaking rule: a public Go struct field has a different `json` or `yaml` name than before, or no
/// longer has the name it had.
///
/// It reads the name each format uses for a field: the part of its tag before the first comma, or
/// the field name when the tag gives none, as `encoding/json` does. A tag of `-` takes the field
/// out of the format, so the field has no name there. The rule reports each format whose name
/// changed, when the old field had a name in it. Changing only the options after the comma, such as
/// `omitempty`, keeps the name and is not reported.
///
/// Example: `FrameOptions` had `json:"x-frame-options,omitempty"` and has
/// `json:"frame-options,omitempty"` now. The rule reports `public example.com/lib.Item.FrameOptions
/// changed its json name x-frame-options -> frame-options`.
///
/// It breaks users because a value written under the old key is no longer read, and a document
/// that still uses the old key is ignored.
///
/// Exceptions: a field with no name in a format before, such as one tagged `-`, is not reported,
/// because no caller used a name there. A removed field is left to OBJECT_DECLARATION_REMOVED.
pub struct StructTagNameChanged;

impl Compare for StructTagNameChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "STRUCT_TAG_NAME_CHANGED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRenamed, Code::DeclarationRemoved],
        message: "public {symbol} changed its {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.same_source_kind() && pair.old.source_kind() == "field")
            .flat_map(|pair| {
                KEYS.into_iter().filter_map(move |key| {
                    let before = wire_name(pair.old, key)?;
                    let after = wire_name(pair.new, key);
                    (after.as_ref() != Some(&before)).then(|| {
                        let shown = after.as_deref().unwrap_or("none");
                        let hit = Hit::about(pair.new, format!("{key} name {before} -> {shown}"))
                            .before(before.clone());
                        match after {
                            Some(after) => hit.code(Code::DeclarationRenamed).after(after),
                            None => hit.code(Code::DeclarationRemoved),
                        }
                    })
                })
            })
            .collect()
    }
}

/// The name the field has in the format `key`, or `None` when its tag takes it out of the format.
fn wire_name(symbol: &Symbol, key: &str) -> Option<String> {
    let tag = tag_text(symbol);
    match tag_value(&tag, key) {
        Some("-") => None,
        Some(value) => {
            let name = value.split(',').next().unwrap_or_default();
            let name = if name.is_empty() { symbol.name() } else { name };
            Some(name.to_string())
        }
        None => Some(symbol.name().to_string()),
    }
}

/// The struct tag of the field without its backquotes, or empty when the field has no tag.
fn tag_text(symbol: &Symbol) -> String {
    symbol
        .shape()
        .attribute("ext.tag")
        .and_then(|raw| serde_json::from_str::<String>(raw).ok())
        .map(|tag| tag.trim().trim_matches('`').to_string())
        .unwrap_or_default()
}

/// The value of `key` in a struct tag such as `json:"name,omitempty" yaml:"name"`, or `None` when
/// the tag does not set it.
fn tag_value<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let mut rest = tag.trim_start();
    while let Some(colon) = rest.find(':') {
        let body = rest[colon + 1..].strip_prefix('"')?;
        let end = body.find('"')?;
        if rest[..colon].trim() == key {
            return Some(&body[..end]);
        }
        rest = body[end + 1..].trim_start();
    }
    None
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "struct_tag_name_changed.test.rs"]
mod tests;
