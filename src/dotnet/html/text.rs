//! Small selector and text helpers for DocFX HTML pages.

use crate::dotnet::raw::node::Lang;
use scraper::{ElementRef, Selector};

pub(crate) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

pub(crate) fn all<'a>(e: ElementRef<'a>, s: &str) -> Vec<ElementRef<'a>> {
    let s = sel(s);
    e.select(&s).collect()
}

pub(crate) fn first<'a>(e: ElementRef<'a>, s: &str) -> Option<ElementRef<'a>> {
    let s = sel(s);
    e.select(&s).next()
}

pub(crate) fn text_of(e: ElementRef) -> String {
    e.text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn raw_text(e: ElementRef) -> String {
    e.text().collect::<String>().trim().to_string()
}

pub(crate) fn lang(v: &str) -> Lang {
    Lang {
        lang: "csharp".into(),
        value: v.into(),
    }
}

pub(crate) fn nonempty(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}

pub(crate) fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
