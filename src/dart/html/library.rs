//! Reads a library page of a `dart doc` page: its functions, properties, constants and typedefs.

use super::super::json::Obj;
use super::context::Cx;
use super::declared::pair_setter;
use super::dom::sel;
use super::entries::{Sig, entry};
use super::member::member;
use super::member_kind::Member;
use super::summary::{doc_lines, rows, summary};
use super::types::type_text;
use crate::base::html::{Entry, Source};
use scraper::ElementRef;
use serde_json::json;

/// The entries of a library page, in row order: functions, getters, setters, variables and
/// typedefs. Each member is declared in the entry file named by `prefix`.
pub(super) fn library_page(doc: ElementRef, prefix: &str, cx: &mut Cx) -> Vec<Entry<Sig>> {
    let Some(main) = doc.select(&sel("#dartdoc-main-content")).next() else {
        return vec![];
    };
    let mut out = vec![];
    for s in main.select(&sel("section.summary")) {
        let Some(sec) = s.value().attr("id") else {
            continue;
        };
        for (dt, dd) in rows(s) {
            match sec {
                "functions" | "properties" | "constants" => {
                    let class = match sec {
                        "functions" => "instance-methods",
                        "properties" => "instance-properties",
                        other => other,
                    };
                    let lib = cx.lib.clone();
                    let Some((m, mut mo)) = member(class, dt, dd, &lib, cx) else {
                        continue;
                    };
                    mo.remove("static");
                    mo.insert("declaredIn".into(), json!(prefix));
                    match m {
                        Member::Method => out.push(entry("function", mo)),
                        Member::Getter => out.push(entry("getter", mo)),
                        Member::Setter => out.push(entry("setter", mo)),
                        Member::Pair => {
                            out.push(entry("setter", pair_setter(&mo)));
                            out.push(entry("getter", mo));
                        }
                        _ => out.push(entry("variable", mo)),
                    }
                }
                "typedefs" => out.extend(typedef(dt, dd, cx)),
                _ => {}
            }
        }
    }
    out
}

/// The typedef a summary row declares: its name, the type it aliases and its docs.
fn typedef(dt: ElementRef, dd: Option<ElementRef>, cx: &mut Cx) -> Option<Entry<Sig>> {
    let n = dt
        .select(&sel(".name"))
        .next()
        .map(|e| Source::Text.read(e))?;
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
    Some(entry("typedef", o))
}
