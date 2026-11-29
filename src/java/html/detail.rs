//! The kind of a member from the section its detail sits in.

use scraper::ElementRef;

/// The kind of a member from the section its detail sits in.
pub(crate) fn detail_kind(detail: ElementRef) -> Option<&'static str> {
    let mut cur = detail.parent();
    while let Some(n) = cur {
        if let Some(e) = ElementRef::wrap(n) {
            if e.value().name() == "section" {
                let class = e.value().attr("class").unwrap_or("");
                let has = |c: &str| class.split_whitespace().any(|x| x == c);
                return if has("constructor-details") {
                    Some("CONSTRUCTOR")
                } else if has("method-details") || has("member-details") {
                    Some("METHOD")
                } else if has("field-details") {
                    Some("FIELD")
                } else if has("constant-details") {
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
