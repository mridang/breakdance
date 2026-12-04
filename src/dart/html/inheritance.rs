//! The supertypes a declaration page lists: its superclass, implemented types, mixins and
//! superclass constraints.

use super::super::json::Obj;
use super::context::Cx;
use super::dom::sel;
use super::types::type_text;
use crate::base::html::Source;
use scraper::ElementRef;
use serde_json::json;

/// Adds the supertype lists of a declaration page: `implements`, `mixins` and `on`, and `extends`.
/// The `Inheritance` chain runs from `Object` down to the type, so the entry before the last one is
/// the superclass.
pub(super) fn decl_inheritance(main: ElementRef, o: &mut Obj, cx: &mut Cx) {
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
        let key = match Source::Text.read(dt).as_str() {
            "Implemented types" => "implements",
            "Mixed in types" => "mixins",
            "Superclass constraints" => "on",
            "Inheritance" => "extends",
            _ => continue,
        };
        let items: Vec<String> = dd.select(&sel("li")).map(|l| type_text(l, cx)).collect();
        if key == "extends" {
            if items.len() >= 3 {
                o.insert(key.into(), json!(items[items.len() - 2]));
            }
        } else {
            o.insert(key.into(), json!(items));
        }
    }
}
