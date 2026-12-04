//! Entry point for TypeDoc HTML pages: reads each page into one snapshot.

use super::*;

/// Convert the page directory of `typedoc --html` into a [`Snapshot`].
pub fn adapt_html(pages_text: &[&str]) -> Result<Snapshot> {
    let reader = Reader {
        dialect: TypeScript,
    };
    let mut pages: Vec<Vec<Entry<TsSig>>> = vec![];
    for text in pages_text {
        let objects = reader.objects(&Page::parse(text))?;
        if !objects.is_empty() {
            pages.push(objects);
        }
    }
    if pages.is_empty() {
        bail!("no TypeDoc declaration page found; give the directory written by `typedoc --html`");
    }
    let package = pages
        .iter()
        .find_map(|p| p[0].extra.get("package")?.as_str())
        .filter(|t| *t != "Documentation")
        .unwrap_or_default()
        .to_string();
    let mut cx = HtmlCtx {
        known: pages.iter().map(|p| p[0].path.clone()).collect(),
        used: HashSet::new(),
        out: vec![],
        unresolved: vec![],
    };
    for page in &pages {
        for object in page {
            cx.build(object, &[]);
        }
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
