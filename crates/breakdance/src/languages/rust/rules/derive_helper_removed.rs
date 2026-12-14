//! Breakage rule `DERIVE_HELPER_REMOVED`.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A derive macro stops declaring one of its helper attributes.
///
/// Example: `#[proc_macro_derive(Serialize, attributes(serde))]` becomes
/// `#[proc_macro_derive(Serialize)]`, and a struct using `#[serde(...)]` no longer compiles.
///
/// Why it breaks: a helper attribute is accepted only when the derive declares it, so every use of
/// it fails to compile.
pub struct DeriveHelperRemoved;

impl Compare for DeriveHelperRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "DERIVE_HELPER_REMOVED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::DeclarationRemoved],
        message: "public {symbol} {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["macro"])
            .into_iter()
            .filter_map(|p| {
                let before = Extension::list(p.old, "derive_helpers");
                let after = Extension::list(p.new, "derive_helpers");
                let lost: Vec<String> = before
                    .into_iter()
                    .filter(|name| !after.contains(name))
                    .collect();
                (!lost.is_empty()).then(|| {
                    let names = lost.join(", ");
                    Hit::about(p.new, format!("no longer declares helper {names}"))
                        .member_named("derive helper", names)
                })
            })
            .collect()
    }
}
