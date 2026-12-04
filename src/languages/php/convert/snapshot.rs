//! The snapshot of the typed input: the classes first, then their members, then the namespace-level
//! functions, sorted by symbol id.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::namespace::Namespace;
use crate::languages::php::convert::scope::Scope;
use crate::languages::php::input::{Class, Input};
use crate::model::*;
use anyhow::Result;
use std::collections::BTreeSet;

impl Input {
    /// Converts the input into a PHP [`Snapshot`]. A class is listed once per name: a repeated
    /// name is dropped and reported, so the first entry wins.
    pub(crate) fn snapshot(self) -> Result<Snapshot> {
        let mut unresolved: Vec<Unresolved> = vec![];
        let classes = self.unique_classes(&mut unresolved);
        let ctx = Ctx::new(&classes);
        unresolved.push(Unresolved {
            symbol: None,
            reason: "the emitter does not dump namespace-level constants".into(),
        });

        let mut symbols: Vec<Symbol> = vec![];
        for &c in &classes {
            let ns = Namespace::of(&c.name).as_str();
            let cs = c.symbol(&ctx, ns);
            let scope = Scope::of(&cs.type_params);
            symbols.push(cs);
            symbols.extend(c.constants.iter().map(|k| k.symbol(&ctx, c, ns, &scope)));
            symbols.extend(c.properties.iter().map(|p| p.symbol(&ctx, c, ns, &scope)));
            symbols.extend(
                c.methods
                    .iter()
                    .map(|m| m.symbol(&ctx, Some(c), ns, &scope)),
            );
        }
        for f in &self.functions {
            let ns = Namespace::of(&f.name).as_str();
            symbols.push(f.symbol(&ctx, None, ns, &Scope::default()));
        }
        Scope::mark_all(&mut symbols);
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

    /// The classes that are kept, in input order. An unnamed entry and a repeated name (a class is
    /// listed once per source location) are dropped and recorded as unresolved.
    fn unique_classes(&self, unresolved: &mut Vec<Unresolved>) -> Vec<&Class> {
        let mut seen = BTreeSet::new();
        let mut uniq: Vec<&Class> = vec![];
        for c in &self.classes {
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
}
