//! Entry point that reads the roave/better-reflection emitter JSON into a [`Snapshot`]. The
//! decisions the reader makes are recorded in [`crate::php::json`].

use crate::model::*;
use crate::php::json::callable::*;
use crate::php::json::class::*;
use crate::php::json::class_members::*;
use crate::php::json::ctx::*;
use crate::php::json::input::*;
use crate::php::json::namespace::*;
use crate::php::json::properties::*;
use crate::php::json::templates::*;
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;

/// Converts the emitter JSON into a PHP [`Snapshot`]. The classes are read first, then the
/// namespace-level functions, and the result is sorted by symbol id.
pub(crate) fn adapt(input: &str) -> Result<Snapshot> {
    let parsed: Input =
        serde_json::from_str(input).context("php: input is not valid better-reflection JSON")?;
    let functions = parsed.functions;
    let Some(classes) = parsed.classes else {
        bail!("php: input has no `classes` array");
    };
    let mut unresolved: Vec<Unresolved> = vec![];
    let uniq = unique_classes(&classes, &mut unresolved);
    let names: Vec<&str> = uniq.iter().map(|c| c.name.as_str()).collect();
    let ctx = Ctx {
        classes: uniq
            .iter()
            .map(|c| (c.name.to_ascii_lowercase(), c.name.clone()))
            .collect(),
        package: common_namespace(&names),
    };
    unresolved.push(Unresolved {
        symbol: None,
        reason: "the emitter does not dump namespace-level constants".into(),
    });

    let mut symbols: Vec<Symbol> = vec![];
    for c in uniq {
        let ns = ns_of(&c.name);
        symbols.push(class_symbol(&ctx, c, ns, &mut unresolved));
        symbols.extend(enum_cases(c));
        symbols.extend(constants(&ctx, c, ns));
        symbols.extend(properties(&ctx, c, ns));
        for m in &c.methods {
            symbols.push(callable(&ctx, Some(c), m, ns));
        }
    }
    for f in &functions {
        let ns = ns_of(&f.name);
        symbols.push(callable(&ctx, None, f, ns));
    }
    mark_type_params(&mut symbols);
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "php".into(),
        package: ctx.package,
        source: SourceInfo {
            tool: parsed
                .tool
                .unwrap_or_else(|| "roave/better-reflection".into()),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}

/// The classes that are kept: an unnamed entry and a repeated name (the emitter lists a class once
/// per source location) are dropped and recorded as unresolved, so the first entry wins.
fn unique_classes<'a>(classes: &'a [Class], unresolved: &mut Vec<Unresolved>) -> Vec<&'a Class> {
    let mut seen = BTreeSet::new();
    let mut uniq: Vec<&Class> = vec![];
    for c in classes {
        if c.name.is_empty() {
            unresolved.push(Unresolved {
                symbol: None,
                reason: "class entry without a name skipped".into(),
            });
        } else if seen.insert(c.name.to_ascii_lowercase()) {
            uniq.push(c);
        } else {
            unresolved.push(Unresolved {
                symbol: Some(c.name.clone()),
                reason: "duplicate class entry in the dump ignored".into(),
            });
        }
    }
    uniq
}
