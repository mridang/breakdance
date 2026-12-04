//! The supertypes a declaration page lists: its superclass, implemented types, mixins and
//! superclass constraints.

use super::context::Cx;
use super::dom::sel;
use super::sig::{Role, Sig};
use super::types::type_text;
use crate::base::html::{Entry, Source};
use scraper::ElementRef;

/// Adds the supertypes of a declaration page to the entry's bases: `implements`, `mixins` and
/// `on`, and `extends`. The `Inheritance` chain runs from `Object` down to the type, so the entry
/// before the last one is the superclass.
pub(super) fn decl_inheritance(main: ElementRef, e: &mut Entry<Sig>, cx: &mut Cx) {
    for dt in main.select(&sel("dt")) {
        if dt.value().attr("id").is_some() {
            continue;
        }
        let Some(dd) = dt
            .next_siblings()
            .filter_map(ElementRef::wrap)
            .find(|s| s.value().name() == "dd")
        else {
            continue;
        };
        let role = match Source::Text.read(dt).as_str() {
            "Implemented types" => Role::Implements,
            "Mixed in types" => Role::Mixins,
            "Superclass constraints" => Role::On,
            "Inheritance" => Role::Extends,
            _ => continue,
        };
        let items: Vec<String> = dd.select(&sel("li")).map(|l| type_text(l, cx)).collect();
        if role == Role::Extends {
            if items.len() >= 3 {
                e.bases.push(items[items.len() - 2].clone());
                e.sig.roles.push(role);
            }
        } else {
            e.sig.roles.extend(items.iter().map(|_| role));
            e.bases.extend(items);
        }
    }
}
