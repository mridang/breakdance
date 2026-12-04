//! The rows of a `dart doc` summary: the feature badges, the summary text, the docs and the row
//! pairs.

use super::super::json::norm;
use super::dom::sel;
use crate::base::html::{Source, has_class};
use scraper::ElementRef;
use scraper::node::Node;

/// Feature badges of a row: `.feature` spans, or the text of a `.features` block that has
/// none (dartdoc writes `factory` as `<div class="constructor-modifier features">factory`).
pub(super) fn features(dt: ElementRef, dd: Option<ElementRef>) -> Vec<String> {
    let blocks = sel(".features");
    let badge = sel(".feature");
    let mut v = vec![];
    for row in std::iter::once(dt).chain(dd) {
        for block in row.select(&blocks) {
            let spans: Vec<String> = block.select(&badge).map(|e| Source::Text.read(e)).collect();
            if spans.is_empty() {
                v.push(Source::Text.read(block));
            } else {
                v.extend(spans);
            }
        }
    }
    v
}

/// Whether a dartdoc row or its name is marked deprecated (`span.name.deprecated`).
pub(super) fn is_deprecated(dt: ElementRef) -> bool {
    has_class(&dt, "deprecated") || dt.select(&sel(".deprecated")).next().is_some()
}

/// The summary of a member: its `dd` without the feature badges, the "available on" line of
/// an extension member and the signature shown under an enum value.
pub(super) fn summary(dd: Option<ElementRef>) -> Option<String> {
    let dd = dd?;
    let mut out = String::new();
    for n in dd.children() {
        match n.value() {
            Node::Text(t) => out.push_str(t),
            Node::Element(_) => {
                if let Some(c) = ElementRef::wrap(n) {
                    let skip = has_class(&c, "features")
                        || has_class(&c, "from-extension")
                        || c.select(&sel(".signature")).next().is_some();
                    if !skip {
                        out.push_str(&c.text().collect::<String>());
                    }
                }
            }
            _ => {}
        }
    }
    let out = norm(&out);
    (!out.is_empty()).then_some(out)
}

pub(super) fn doc_lines(s: &str) -> String {
    s.lines()
        .map(|l| format!("/// {l}").trim_end().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn rows<'a>(section: ElementRef<'a>) -> Vec<(ElementRef<'a>, Option<ElementRef<'a>>)> {
    let mut out = vec![];
    for dt in section.select(&sel("dt")) {
        let dd = dt
            .next_siblings()
            .filter_map(ElementRef::wrap)
            .find(|s| s.value().name() == "dd");
        out.push((dt, dd));
    }
    out
}
