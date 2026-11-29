//! Assembles the snapshot from the dump: packages, symbols, unresolved entries and sorting.

use super::*;

pub(in crate::python) fn adapt_value(root: &Value, tool: &str) -> Result<Snapshot> {
    let obj = root
        .as_object()
        .ok_or_else(|| anyhow!("griffe dump must be a JSON object"))?;
    let mut packages: Vec<(&str, &Value)> = Vec::new();
    if obj.get("kind").and_then(Value::as_str).is_some() {
        let name = obj.get("name").and_then(Value::as_str).unwrap_or("");
        packages.push((name, root));
    } else {
        for (k, v) in obj {
            if v.get("kind").and_then(Value::as_str) != Some("module") {
                bail!("top-level entry `{k}` is not a griffe module object");
            }
            packages.push((k.as_str(), v));
        }
    }
    if packages.is_empty() {
        bail!("griffe dump contains no packages");
    }

    let mut cx = Ctx {
        roots: packages.iter().map(|(n, _)| n.to_string()).collect(),
        index: BTreeMap::new(),
        out: Vec::new(),
        unresolved: Vec::new(),
        unsupported: BTreeSet::new(),
        tparams: Vec::new(),
    };
    for (name, node) in &packages {
        cx.index_node(name, node);
    }
    for (name, node) in &packages {
        cx.emit_module(name, node, None, true);
    }
    for u in std::mem::take(&mut cx.unsupported) {
        cx.unresolved.push(Unresolved {
            symbol: None,
            reason: format!("unsupported griffe expression kind {u}; printed as placeholder"),
        });
    }
    let mut symbols = cx.out;
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    symbols.dedup_by(|a, b| a.id == b.id);
    let mut unresolved = cx.unresolved;
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    unresolved.dedup();
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "python".into(),
        package: packages
            .iter()
            .map(|(n, _)| *n)
            .collect::<Vec<_>>()
            .join(","),
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}
