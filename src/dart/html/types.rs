//! The type links and type text of a `dart doc` page: the type a link names and the names a type
//! leaves unlinked.

use super::context::Cx;
use super::dom::sel;
use crate::base::html::Source;
use scraper::ElementRef;

/// The type name and declaring library a link points to. Classes, mixins and extension types are
/// `Name-kind.html`; enums, extensions and typedefs are a bare `Name.html`, which is a type only in
/// a
/// library directory (or `dart:`), never in a member's directory (`Repo/find.html`).
fn link_target(href: &str, cx: &Cx) -> Option<(String, String)> {
    let path = href.split(['#', '?']).next()?;
    let segs: Vec<&str> = path.split('/').collect();
    let file = segs.last()?.strip_suffix(".html")?;
    let dir = *segs.get(segs.len().checked_sub(2)?)?;
    let external = path.starts_with("http://") || path.starts_with("https://");
    let name = match file.split_once('-') {
        Some((name, kind)) => {
            if !matches!(
                kind,
                "class" | "enum" | "mixin" | "extension" | "extension-type" | "typedef"
            ) {
                return None;
            }
            name
        }
        None => {
            let in_lib = cx.libs.contains_key(dir) || dir.starts_with("dart-");
            if !in_lib || (external && !dir.starts_with("dart-")) {
                return None;
            }
            file
        }
    };
    let lib = if external {
        if let Some(core) = dir.strip_prefix("dart-") {
            format!("dart:{core}")
        } else {
            let rest = path.split("/documentation/").nth(1)?;
            let pkg = rest.split('/').next()?;
            format!("package:{pkg}/{dir}.dart")
        }
    } else if let Some(own) = cx.libs.get(dir) {
        own.clone()
    } else {
        format!("package:{dir}/{dir}.dart")
    };
    Some((name.to_string(), lib))
}

fn idents(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .filter(|w| !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()))
        .map(String::from)
        .collect()
}

/// Text of a type, recording where its links lead and which names are not linked. Parameter names
/// of
/// a function type are not types, so they are not recorded.
pub(super) fn type_text(e: ElementRef, cx: &mut Cx) -> String {
    for a in e.select(&sel("a")) {
        if let Some((n, l)) = a.value().attr("href").and_then(|h| link_target(h, cx)) {
            cx.refs.entry(n).or_default().insert(l);
        }
    }
    for node in e.descendants() {
        let Some(t) = node.value().as_text() else {
            continue;
        };
        let named = node.ancestors().any(|x| {
            x.value().as_element().is_some_and(|el| {
                el.attr("class")
                    .is_some_and(|c| c.contains("parameter-name"))
            })
        });
        let linked = node
            .ancestors()
            .any(|x| x.value().as_element().is_some_and(|el| el.name() == "a"));
        if !linked && !named {
            cx.unlinked.extend(idents(t));
        }
    }
    Source::Text
        .read(e)
        .trim_start_matches(['\u{2190}', '\u{2192}', '\u{2194}'])
        .trim()
        .to_string()
}
