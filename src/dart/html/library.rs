//! Reads a library page of a `dart doc` page: its functions, properties, constants and typedefs.

use super::super::json::Obj;
use super::context::{Cx, arr};
use super::declared::pair_setter;
use super::dom::sel;
use super::member::member;
use super::member_kind::Member;
use super::summary::{doc_lines, rows, summary};
use super::types::type_text;
use crate::base::html::Source;
use scraper::Html;
use serde_json::json;

pub(super) fn library_page(doc: &Html, root: &mut Obj, prefix: &str, cx: &mut Cx) {
    let Some(main) = doc.select(&sel("#dartdoc-main-content")).next() else {
        return;
    };
    for s in main.select(&sel("section.summary")) {
        let Some(sec) = s.value().attr("id") else {
            continue;
        };
        for (dt, dd) in rows(s) {
            match sec {
                "functions" | "properties" | "constants" => {
                    let class = if sec == "functions" {
                        "instance-methods"
                    } else {
                        sec
                    };
                    let class = if sec == "properties" {
                        "instance-properties"
                    } else {
                        class
                    };
                    let lib = cx.lib.clone();
                    let Some((m, mut mo)) = member(class, dt, dd, &lib, cx) else {
                        continue;
                    };
                    mo.remove("static");
                    mo.insert("declaredIn".into(), json!(prefix));
                    match m {
                        Member::Method => arr(root, "functions", mo),
                        Member::Getter => arr(root, "getters", mo),
                        Member::Setter => arr(root, "setters", mo),
                        Member::Pair => {
                            arr(root, "setters", pair_setter(&mo));
                            arr(root, "getters", mo);
                        }
                        _ => arr(root, "variables", mo),
                    }
                }
                "typedefs" => {
                    let Some(n) = dt
                        .select(&sel(".name"))
                        .next()
                        .map(|e| Source::Text.read(e))
                    else {
                        continue;
                    };
                    let sig = dt
                        .select(&sel(".signature"))
                        .next()
                        .map(|e| type_text(e, cx))
                        .unwrap_or_default();
                    let mut o = Obj::new();
                    o.insert("name".into(), json!(n));
                    o.insert(
                        "aliasedType".into(),
                        json!(sig.trim_start_matches('=').trim()),
                    );
                    if let Some(d) = summary(dd) {
                        o.insert("doc".into(), json!(doc_lines(&d)));
                    }
                    arr(root, "typedefs", o);
                }
                _ => {}
            }
        }
    }
}
