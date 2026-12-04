//! The type parameters of a declaration heading or a member's signature on a `dart doc` page.

use super::dom::sel;
use super::sig::TypeParam;
use crate::base::html::{Source, has_class};
use scraper::ElementRef;

/// The type parameters of a declaration heading.
pub(super) fn type_params(main: ElementRef) -> Vec<TypeParam> {
    type_params_in(main, "h1 .type-parameter")
}

/// The type parameters under `scope` (`h1` of a declaration, or a member's signature). A bound
/// names its own type parameters inside the outer span, so those are not new ones.
pub(super) fn type_params_in(main: ElementRef, scope: &str) -> Vec<TypeParam> {
    main.select(&sel(scope))
        .filter(|p| {
            !p.ancestors()
                .filter_map(ElementRef::wrap)
                .any(|a| has_class(&a, "type-parameter"))
        })
        .map(|p| {
            let t = Source::Text.read(p);
            match t.split_once(" extends ") {
                Some((n, b)) => TypeParam {
                    name: n.to_string(),
                    bound: Some(b.to_string()),
                },
                None => TypeParam {
                    name: t,
                    bound: None,
                },
            }
        })
        .collect()
}
