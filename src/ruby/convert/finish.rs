//! Sorts the merged symbols and notes, marks what HTML lacks, and assembles the snapshot.

use super::ext::Ext;
use super::merge::Merge;
use crate::model::{Kind, SCHEMA_VERSION, Snapshot, SourceInfo, Symbol};

/// Assembles the snapshot from a finished merge: symbols sorted by id, HTML gaps noted, notes
/// sorted.
pub(crate) fn finish(
    m: Merge<'_>,
    root: Option<String>,
    tool: String,
    yard_version: Option<String>,
    format_version: Option<String>,
) -> Snapshot {
    let Merge {
        html, mut un, syms, ..
    } = m;
    let mut symbols: Vec<Symbol> = syms.into_values().collect();
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    if html {
        for s in &mut symbols {
            let lacks: &[&str] = match s.kind {
                Kind::Class | Kind::Mixin => &["line", "rbs_declaration"],
                Kind::Constant => &["rbs_type"],
                Kind::Method | Kind::Constructor | Kind::Property => {
                    &["rbs_signature", "rbs_overloads"]
                }
                _ => &[],
            };
            if !lacks.is_empty() {
                Ext::new(&mut s.ext).set_texts("html_lacks", lacks);
            }
        }
    }
    un.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "ruby".into(),
        package: root.unwrap_or_default(),
        source: SourceInfo {
            tool,
            tool_version: yard_version,
            format_version,
        },
        symbols,
        unresolved: un,
    }
}
