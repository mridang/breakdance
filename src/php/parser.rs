//! Entry point that converts the typed PHP input ([`crate::php::input`]) into a [`Snapshot`]. The
//! decisions the conversion makes are recorded in [`crate::php::convert`].

use crate::model::*;
use crate::php::convert::callable::*;
use crate::php::convert::class::*;
use crate::php::convert::constants::*;
use crate::php::convert::ctx::*;
use crate::php::convert::namespace::*;
use crate::php::convert::properties::*;
use crate::php::convert::templates::*;
use crate::php::input::{Class, Input};
use anyhow::Result;
use std::collections::BTreeSet;

/// Converts the input into a PHP [`Snapshot`]. The classes are converted first, then the
/// namespace-level functions, and the result is sorted by symbol id.
pub(crate) fn adapt(input: Input) -> Result<Snapshot> {
    let mut unresolved: Vec<Unresolved> = vec![];
    let uniq = unique_classes(&input.classes, &mut unresolved);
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
        let cs = class_symbol(&ctx, c, ns);
        let scope: Vec<String> = cs.type_params.iter().map(|t| t.name.clone()).collect();
        symbols.push(cs);
        symbols.extend(constants(&ctx, c, ns, &scope));
        symbols.extend(properties(&ctx, c, ns, &scope));
        for m in &c.methods {
            symbols.push(callable(&ctx, Some(c), m, ns, &scope));
        }
    }
    for f in &input.functions {
        let ns = ns_of(&f.name);
        symbols.push(callable(&ctx, None, f, ns, &[]));
    }
    mark_type_params(&mut symbols);
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "php".into(),
        package: ctx.package,
        source: SourceInfo {
            tool: "phpDocumentor".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}

/// The classes that are kept: an unnamed entry and a repeated name (a class is listed once per
/// source location) are dropped and recorded as unresolved, so the first entry wins.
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
