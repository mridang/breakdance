//! The kind of a member from the section its detail sits in.

use crate::base::html::has_class;
use scraper::ElementRef;

/// The kind of a member from the section its detail sits in.
pub(crate) fn detail_kind(detail: ElementRef) -> Option<&'static str> {
    let mut cur = detail.parent();
    while let Some(n) = cur {
        if let Some(e) = ElementRef::wrap(n) {
            if e.value().name() == "section" {
                return if has_class(&e, "constructor-details") {
                    Some("CONSTRUCTOR")
                } else if has_class(&e, "method-details") || has_class(&e, "member-details") {
                    Some("METHOD")
                } else if has_class(&e, "field-details") {
                    Some("FIELD")
                } else if has_class(&e, "constant-details") {
                    Some("ENUM_CONSTANT")
                } else {
                    None
                };
            }
        }
        cur = n.parent();
    }
    None
}
