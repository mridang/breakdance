//! The METHOD_NOW_FINAL breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::public_or_protected;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// A public or protected method of a public container (declared or inherited) becomes final.
/// A declared method reports itself; an inherited one reports the container.
fn method_now_final(old: &Side, new: &Side) -> Vec<String> {
    let mut out = Vec::new();
    for container in old.symbols() {
        let c = container.qualified.as_str();
        if !old.is_public(c) {
            continue;
        }
        for member in old.members(c) {
            let Some(before) = old.get(&member.id) else {
                continue;
            };
            if before.kind != Some(SymbolKind::Method)
                || !public_or_protected(before)
                || before.modifiers.contains(&Modifier::Final)
            {
                continue;
            }
            let became_final = new.declarations(c, &member.sig).iter().any(|id| {
                new.get(id).is_some_and(|now| {
                    now.kind == Some(SymbolKind::Method) && now.modifiers.contains(&Modifier::Final)
                })
            });
            if became_final {
                let declared_here = before.parent.as_deref() == Some(c);
                out.push(if declared_here {
                    before.qualified.clone()
                } else {
                    c.to_string()
                });
            }
        }
    }
    out
}

/// Catches a public or protected method of a public class, declared or inherited, that becomes
/// final.
/// Example: `public void run()` becomes `public final void run()`.
/// It breaks users because every subclass that overrides the method stops compiling.
/// Exceptions: methods that were already final, and private or package-private methods.
pub struct MethodNowFinal;

impl Rule for MethodNowFinal {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "METHOD_NOW_FINAL"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public or protected method in {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, method_now_final)
    }
}
