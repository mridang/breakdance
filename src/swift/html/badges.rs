//! The badges of a DocC page: platform availability, the deprecation badge and the requirement
//! badge.

use super::dom::{platform, sel};
use super::sig::{Platform, Requirement};
use crate::base::html::Source;
use scraper::ElementRef;

/// The platform versions of the page.
pub(super) fn platforms(doc: ElementRef) -> Vec<Platform> {
    doc.select(&sel(".availability .platform"))
        .filter_map(|p| platform(&Source::Text.read(p)))
        .collect()
}

/// Whether the deprecation badge shows.
pub(super) fn deprecated(doc: ElementRef) -> bool {
    doc.select(&sel(".current ~ .badge-deprecated"))
        .next()
        .is_some()
}

/// The requirement from the `Required` or `Optional` badge of a protocol member.
pub(super) fn requirement(doc: ElementRef) -> Option<Requirement> {
    doc.select(&sel(".requirement-metadata strong"))
        .next()
        .map(|e| Source::Text.read(e))
        .and_then(|t| match t.as_str() {
            "Required" => Some(Requirement::Required),
            "Optional" => Some(Requirement::Optional),
            _ => None,
        })
}
