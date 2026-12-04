//! The badges of a DocC page: platform availability, the deprecation badge and the requirement
//! badge.

use super::dom::{platform, sel, text_of};
use scraper::Html;
use serde_json::{Value, json};

/// The platform versions of the page, plus an unconditional deprecation when its badge shows.
pub(super) fn availability(doc: &Html) -> Vec<Value> {
    let mut availability: Vec<Value> = doc
        .select(&sel(".availability .platform"))
        .filter_map(|p| platform(&text_of(p)))
        .collect();
    let deprecated = doc
        .select(&sel(".current ~ .badge-deprecated"))
        .next()
        .is_some();
    if deprecated {
        availability.push(json!({"domain": "*", "isUnconditionallyDeprecated": true}));
    }
    availability
}

/// The requirement kind from the `Required` or `Optional` badge of a protocol member.
pub(super) fn requirement(doc: &Html) -> Option<&'static str> {
    doc.select(&sel(".requirement-metadata strong"))
        .next()
        .map(text_of)
        .and_then(|t| match t.as_str() {
            "Required" => Some("requirementOf"),
            "Optional" => Some("optionalRequirementOf"),
            _ => None,
        })
}
