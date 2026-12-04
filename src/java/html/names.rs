//! Package and kind of a class page, read from its meta tag and its heading.

use super::text::sel;
use scraper::ElementRef;

/// The package from the `description` meta tag ("declaration: package: demo, class: X").
pub(crate) fn package_of(doc: ElementRef) -> String {
    doc.select(&sel("meta[name=description]"))
        .next()
        .and_then(|m| m.value().attr("content"))
        .and_then(|c| c.split_once("package: ").map(|(_, r)| r))
        .and_then(|r| r.split(',').next())
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty() && p != "unnamed package")
        .unwrap_or_default()
}

pub(crate) fn kind_of(title: &str) -> &'static str {
    if title.starts_with("Annotation") {
        "ANNOTATION_TYPE"
    } else if title.starts_with("Enum") {
        "ENUM"
    } else if title.starts_with("Record") {
        "RECORD"
    } else if title.starts_with("Interface") {
        "INTERFACE"
    } else {
        "CLASS"
    }
}
