//! The type parameters of a declaration heading or a member's signature on a `dart doc` page.

use super::dom::sel;
use crate::base::html::{Source, has_class};
use scraper::ElementRef;
use serde_json::{Value, json};

pub(super) fn type_params(main: ElementRef) -> Vec<Value> {
    type_params_in(main, "h1 .type-parameter")
}

/// The type parameters under `scope`. A bound names its own type parameters inside the outer span,
/// so those are not new ones.
/// The type parameters under `scope` (`h1` of a declaration, or a member's signature).
pub(super) fn type_params_in(main: ElementRef, scope: &str) -> Vec<Value> {
    main.select(&sel(scope))
        .filter(|p| {
            !p.ancestors()
                .filter_map(ElementRef::wrap)
                .any(|a| has_class(&a, "type-parameter"))
        })
        .map(|p| {
            let t = Source::Text.read(p);
            let (name, bound) = match t.split_once(" extends ") {
                Some((n, b)) => (n.to_string(), Some(b.to_string())),
                None => (t, None),
            };
            match bound {
                Some(b) => json!({"name": name, "bound": b}),
                None => json!({"name": name}),
            }
        })
        .collect()
}
