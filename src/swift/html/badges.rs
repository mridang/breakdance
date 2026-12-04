//! The badges of a DocC page: platform availability, the deprecation badge and the requirement
//! badge.

use super::dom::{platform, sel};
use crate::base::html::Source;
use scraper::ElementRef;
use serde_json::{Value, json};

/// The platform versions of the page, plus an unconditional deprecation when its badge shows.
pub(super) fn availability(doc: ElementRef) -> Vec<Value> {
    let mut availability: Vec<Value> = doc
        .select(&sel(".availability .platform"))
        .filter_map(|p| platform(&Source::Text.read(p)))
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
pub(super) fn requirement(doc: ElementRef) -> Option<&'static str> {
    doc.select(&sel(".requirement-metadata strong"))
        .next()
        .map(|e| Source::Text.read(e))
        .and_then(|t| match t.as_str() {
            "Required" => Some("requirementOf"),
            "Optional" => Some("optionalRequirementOf"),
            _ => None,
        })
}
