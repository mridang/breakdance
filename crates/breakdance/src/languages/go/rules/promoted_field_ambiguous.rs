//! The PROMOTED_FIELD_AMBIGUOUS rule: a public Go struct gained a promoted field name that two of its
//! embedded types share, so a selector on that name no longer compiles.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;
use std::collections::{BTreeMap, BTreeSet};

/// Breaking rule: a public struct has a field name that two of its embedded structs both promote at
/// the same depth, and the name is not one of its own fields or methods.
///
/// It catches each such name the new struct has and the old one did not. Only the fields of the
/// structs the snapshot declares are counted, one level down, so an embedded type that is declared
/// elsewhere or a name promoted from deeper does not make a name ambiguous.
///
/// Example: `Tag` embeds `Base`, which has `Name string`, and gains an embedded `Extra`, which has
/// `Name int`. The rule reports `public example.com/lib.Tag has an ambiguous promoted field Name`.
///
/// It breaks users because `t.Name` no longer compiles for a `Tag`, although the struct still builds.
///
/// Exceptions: a name the struct declares itself, as a field or as a method, is not ambiguous, and a
/// name that was already ambiguous in the old snapshot is not reported again.
pub struct PromotedFieldAmbiguous;

impl Compare for PromotedFieldAmbiguous {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROMOTED_FIELD_AMBIGUOUS",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberMadeAmbiguous],
        message: "public {symbol} has an ambiguous promoted field {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.source_kind() == "struct")
            .filter(|pair| pair.new.source_kind() == "struct")
            .flat_map(|pair| {
                let before = ambiguous_names(change.base(), pair.old);
                ambiguous_names(change.head(), pair.new)
                    .into_iter()
                    .filter(move |name| !before.contains(name))
                    .map(move |name| Hit::about(pair.new, name.clone()).member_named("field", name))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// The names a struct promotes from two or more of its embedded structs at the same depth, and does
/// not declare itself as a field or a method. Only embedded structs the snapshot declares count.
fn ambiguous_names(side: &Side, owner: &Symbol) -> BTreeSet<String> {
    let own: BTreeSet<String> = side
        .children(owner.qualified())
        .into_iter()
        .map(|symbol| symbol.name().to_string())
        .chain(
            side.methods_of(owner.qualified())
                .into_iter()
                .flatten()
                .cloned(),
        )
        .collect();
    let mut promoted: BTreeMap<String, usize> = BTreeMap::new();
    for embedded in owner.shape().supertype_names() {
        let Some(struct_type) = side.get(embedded).filter(|s| s.source_kind() == "struct") else {
            continue;
        };
        let names: BTreeSet<String> = side
            .children(struct_type.qualified())
            .into_iter()
            .filter(|symbol| symbol.source_kind() == "field")
            .map(|symbol| symbol.name().to_string())
            .collect();
        for name in names {
            *promoted.entry(name).or_insert(0) += 1;
        }
    }
    promoted
        .into_iter()
        .filter(|(name, count)| *count >= 2 && !own.contains(name))
        .map(|(name, _)| name)
        .collect()
}
