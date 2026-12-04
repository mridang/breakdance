//! Builds index and call signatures of interfaces from HTML pages.

use super::*;

impl HtmlCtx {
    pub(crate) fn index_signature(&mut self, p: &HtmlPage, li: ElementRef, scope: &[String]) {
        let Some(sig_el) = first_child(li, "div", Some("tsd-signature")) else {
            return;
        };
        let sig = parse_sig(&Source::Text.read(sig_el));
        let Some(key) = sig.index_key.clone() else {
            self.note(&p.id, "index signature without a key");
            return;
        };
        let key_type = key
            .split_once(':')
            .map(|(_, t)| t.trim().replace(' ', ""))
            .unwrap_or_else(|| "any".into());
        let id = self.unique(format!("{}#[{key_type}]", p.id));
        let mut s = Symbol::new(id, Kind::Other, format!("[{key}]"));
        s.parent = Some(p.id.clone());
        s.ty = sig.ty.as_deref().map(|t| type_ref(t, scope));
        s.ext.insert("ts_kind".into(), json!("index_signature"));
        self.out.push(s);
    }

    /// Interface call signatures are not member sections; they are lines of the header block.
    pub(crate) fn call_signatures(&mut self, p: &HtmlPage, scope: &[String]) {
        let root = p.doc.root_element();
        let Some(header) = all(root, "div.col-content > div.tsd-signature")
            .into_iter()
            .next()
        else {
            return;
        };
        for line in signature_lines(header) {
            let line = line.trim().trim_end_matches(';').trim();
            if !(line.starts_with('(') || line.starts_with('<')) {
                continue;
            }
            let sig = parse_sig(&format!("call{line}"));
            if sig.params.is_none() {
                continue;
            }
            let entry = Entry {
                kind: Some(K_CALL.into()),
                sig,
                doc: HtmlDoc::default(),
                location: None,
                relations: vec![],
                defaults: vec![],
            };
            let slot = Slot {
                name: "()".into(),
                base: format!("{}#()", p.id),
                parent: Some(p.id.clone()),
                visibility: Visibility::Public,
                modifiers: vec![],
            };
            self.callable(Kind::Method, slot, &entry, scope);
            if let Some(last) = self.out.last_mut() {
                last.ext.insert("call_signature".into(), json!(true));
            }
        }
    }
}
