//! Reads one TypeDoc HTML page: its breadcrumb, title and declaration kind.

use super::*;

pub(crate) fn read_page(page: &Page) -> Option<HtmlPage> {
    let root = page.root();
    let h1 = one(root, "div.tsd-page-title h1")?;
    let title = own_text(h1, &["code"]);
    let (kind, rest) = KIND_WORDS
        .iter()
        .find_map(|(word, k)| title.strip_prefix(*word).map(|r| (*k, r)))?;
    let tags = tag_texts(h1);
    let mut crumbs: Vec<String> = all(root, "div.tsd-page-title ul.tsd-breadcrumb li")
        .into_iter()
        .map(|e| Source::Text.read(e))
        .collect();
    let name = crumbs
        .pop()
        .unwrap_or_else(|| rest.split('<').next().unwrap_or("").trim().to_string());
    if name.is_empty() {
        return None;
    }
    let generics = rest
        .trim()
        .strip_prefix(name.as_str())
        .map(str::trim)
        .filter(|g| g.starts_with('<'))
        .map(str::to_string);
    let id = crumbs
        .iter()
        .chain(std::iter::once(&name))
        .cloned()
        .collect::<Vec<_>>()
        .join(".");
    Some(HtmlPage {
        kind,
        name,
        owner: crumbs,
        id,
        generics,
        is_abstract: tags.iter().any(|t| t == "Abstract"),
        is_const: tags.iter().any(|t| t == "Const"),
        labels: tags,
    })
}
