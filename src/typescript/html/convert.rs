//! Entry point for TypeDoc HTML pages: reads each page into one snapshot.

use super::*;

/// Convert the page directory of `typedoc --html` into a [`Snapshot`].
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let pages: Vec<HtmlPage> = pages.iter().filter_map(|t| read_page(t)).collect();
    if pages.is_empty() {
        bail!("no TypeDoc declaration page found; give the directory written by `typedoc --html`");
    }
    let package = pages
        .iter()
        .find_map(|p| one(p.doc.root_element(), "a.title"))
        .map(|e| Source::Text.read(e))
        .filter(|t| t != "Documentation")
        .unwrap_or_default();
    let mut cx = HtmlCtx {
        known: pages.iter().map(|p| p.id.clone()).collect(),
        used: HashSet::new(),
        out: vec![],
        unresolved: vec![],
    };
    for p in &pages {
        cx.page(p);
    }
    cx.out.sort_by(|a, b| a.id.cmp(&b.id));
    cx.unresolved
        .sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "typescript".into(),
        package,
        source: SourceInfo {
            tool: "typedoc".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: cx.out,
        unresolved: cx.unresolved,
    })
}
