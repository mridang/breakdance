//! Rustdoc HTML conversion of parse.

use super::*;
use scraper::Html;

impl Page {
    pub(crate) fn parse(src: &str) -> Option<Page> {
        let doc = Html::parse_document(src);
        let generator = doc.select(&sel("meta[name=generator]")).next()?;
        if generator.value().attr("content") != Some("rustdoc") {
            return None;
        }
        let body = doc.select(&sel("body")).next()?;
        let classes: Vec<String> = body
            .value()
            .attr("class")
            .unwrap_or("")
            .split_whitespace()
            .map(str::to_string)
            .collect();
        let is_crate = classes.iter().any(|c| c == "crate");
        let kind = classes
            .iter()
            .find(|c| c.as_str() != "rustdoc" && c.as_str() != "crate")?
            .clone();
        let title_el = doc.select(&sel("title")).next()?;
        let title = collapse_whitespace(&raw_text(title_el, keep));
        let title = title.strip_suffix(" - Rust").unwrap_or(&title).to_string();
        let version = doc
            .select(&sel("meta[name=rustdoc-vars]"))
            .next()
            .map(|m| attr_of(&m, "data-rustdoc-version"))
            .and_then(|v| v.split_whitespace().next().map(str::to_string));
        let (name, module) = if kind == "mod" {
            if title.contains(' ') {
                return None;
            }
            let name = title.rsplit("::").next().unwrap_or(&title).to_string();
            (name, title)
        } else {
            let (name, module) = title.split_once(" in ")?;
            (name.trim().to_string(), module.trim().to_string())
        };
        Some(Page {
            doc,
            kind,
            is_crate,
            module,
            name,
            version,
        })
    }
}
