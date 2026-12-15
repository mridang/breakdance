use super::*;

pub(super) fn fetch_edits(mut snap: Snapshot, response: &TypeRef, generic: &TypeRef) -> Snapshot {
    let fetch = index_of(&snap, "example.com/lib.Client.Fetch");
    snap.symbols[fetch].docs = Some("Fetch returns the response.".into());
    snap.symbols[fetch].deprecated = Some(Deprecation {
        message: Some("use Do".into()),
        since: Some("v1.2".into()),
        for_removal: true,
    });
    snap.symbols[fetch].annotations = vec!["@Cached(ttl=5)".into(), "@Audit".into()];
    snap.symbols[fetch].location = Some(Location {
        linked: false,
        file: "client.go".into(),
        line: Some(7),
    });
    snap.symbols[fetch].modifiers = vec!["static".into(), "pointer-receiver".into()];
    snap.symbols[fetch].ty = Some(generic.clone());
    snap.symbols[fetch].signature = Some(Signature {
        params: vec![
            Param {
                name: "ctx".into(),
                kind: ParamKind::Positional,
                ty: Some(named("Context")),
                optional: false,
                default: None,
            },
            Param {
                name: "opts".into(),
                kind: ParamKind::KeywordVariadic,
                ty: Some(generic.clone()),
                optional: true,
                default: Some("{}".into()),
            },
            Param {
                name: "cb".into(),
                kind: ParamKind::Block,
                ty: None,
                optional: false,
                default: None,
            },
        ],
        returns: Some(generic.clone()),
        throws: vec![named("error"), response.clone()],
    });

    snap
}
