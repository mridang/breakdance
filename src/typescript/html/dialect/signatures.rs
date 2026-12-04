//! Reads the index signatures and call signatures of interface pages.

use super::*;

/// An index signature such as `[key: string]: T`, or a note when it has no key.
pub(crate) fn index(p: &HtmlPage, li: ElementRef) -> Option<Entry<TsSig>> {
    let sig_el = first_child(li, "div", Some("tsd-signature"))?;
    let sig = parse_sig(&Source::Text.read(sig_el));
    let Some(key) = sig.index_key.clone() else {
        return Some(note(&p.id, "index signature without a key"));
    };
    let key_type = key
        .split_once(':')
        .map(|(_, t)| t.trim().replace(' ', ""))
        .unwrap_or_else(|| "any".into());
    let path = format!("{}#[{key_type}]", p.id);
    let mut e = object(
        "index_signature",
        &format!("[{key}]"),
        path,
        vec![],
        TsSig::default(),
    );
    e.sig.sig = sig;
    e.extra.insert("parent".into(), json!(p.id));
    Some(e)
}

/// Interface call signatures are not member sections; they are lines of the header block.
pub(crate) fn calls(p: &HtmlPage, root: ElementRef) -> Vec<Entry<TsSig>> {
    let Some(header) = all(root, "div.col-content > div.tsd-signature")
        .into_iter()
        .next()
    else {
        return vec![];
    };
    let mut out = vec![];
    for line in signature_lines(header) {
        let line = line.trim().trim_end_matches(';').trim();
        if !(line.starts_with('(') || line.starts_with('<')) {
            continue;
        }
        let sig = parse_sig(&format!("call{line}"));
        if sig.params.is_none() {
            continue;
        }
        let mut e = object(
            "call_signature",
            "()",
            format!("{}#()", p.id),
            vec![],
            TsSig::default(),
        );
        e.sig.sig = sig;
        place(&mut e, Some(p.id.clone()), Visibility::Public, vec![]);
        out.push(e);
    }
    out
}
