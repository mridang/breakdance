//! Breakage rule `IMPL_ASSOCIATED_TYPE_CHANGED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use serde_json::Value;

/// A type's impl of a public trait gives a different type for an associated type than it did before.
///
/// Example: `impl Shape for Square { type Unit = f64; }` becomes `type Unit = f32;`.
///
/// Why it breaks: callers that rely on the associated type, such as a function that returns the
/// value of `Shape::Unit` and is then used as an `f64`, no longer compile.
///
/// Exceptions: associated types an impl did not write in the old version, and impls whose trait
/// the new version no longer has.
pub struct ImplAssociatedTypeChanged;

impl Compare for ImplAssociatedTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "IMPL_ASSOCIATED_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed associated type {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union"])
            .into_iter()
            .flat_map(|p| {
                let old = impls_of(p.old.shape().attribute("ext.trait_impls"));
                let new = impls_of(p.new.shape().attribute("ext.trait_impls"));
                changed_types(&old, &new)
                    .into_iter()
                    .map(move |(name, before, after)| {
                        Hit::about(p.new, format!("{name} from {before} to {after}"))
                            .member_named("associated type", name)
                            .change(before, after)
                    })
            })
            .collect()
    }
}

/// The trait impl entries of a type, read from its `trait_impls` attribute.
fn impls_of(attribute: Option<&str>) -> Vec<Value> {
    attribute
        .and_then(|text| serde_json::from_str::<Vec<Value>>(text).ok())
        .unwrap_or_default()
}

/// Each associated type that an impl of the same trait gave a different type, as
/// `(name, before, after)`. An associated type the old impl did not write is not compared.
pub(crate) fn changed_types(old: &[Value], new: &[Value]) -> Vec<(String, String, String)> {
    old.iter()
        .flat_map(|before| {
            let name = before["trait"].as_str().unwrap_or("");
            let after = new.iter().find(|entry| entry["trait"] == before["trait"]);
            let types = before["assoc_types"].as_object().into_iter().flatten();
            types.filter_map(move |(item, was)| {
                let now = after?["assoc_types"][item].as_str()?;
                let was = was.as_str()?;
                (was != now).then(|| (format!("{name}::{item}"), was.to_string(), now.to_string()))
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "impl_associated_type_changed.test.rs"]
mod tests;
