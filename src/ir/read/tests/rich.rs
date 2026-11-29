use super::fetch::fetch_edits;
use super::*;

/// A snapshot that uses every field the model has, beyond what the fixtures carry.
pub(super) fn rich() -> Snapshot {
    let snap = source_edits(parse(GO));

    let response = TypeRef {
        text: "*Response".into(),
        origin: Origin::Internal,
        target: Some("example.com/lib.Response".into()),
        args: vec![],
        nullable: Some(true),
    };
    let generic = TypeRef {
        text: "List[*Response]".into(),
        origin: Origin::Builtin,
        target: None,
        args: vec![response.clone()],
        nullable: Some(false),
    };

    let snap = fetch_edits(snap, &response, &generic);
    let snap = type_edits(snap, &generic);
    snap
}

fn source_edits(mut snap: Snapshot) -> Snapshot {
    snap.source.tool_version = Some("1.2.3".into());
    snap.source.format_version = Some("2".into());
    snap.unresolved = vec![
        Unresolved {
            symbol: Some("example.com/lib.Gone".into()),
            reason: "declared in a file that did not parse".into(),
        },
        Unresolved {
            symbol: None,
            reason: "module path not in input".into(),
        },
    ];

    snap
}

fn type_edits(mut snap: Snapshot, generic: &TypeRef) -> Snapshot {
    let new_client = index_of(&snap, "example.com/lib.NewClient");
    snap.symbols[new_client].type_params = vec![TypeParam {
        name: "T".into(),
        bounds: vec![named("any"), generic.clone()],
        variance: Some("out".into()),
        default: Some(named("int")),
    }];
    snap.symbols[new_client].value = Some("\"v1\"".into());

    let client = index_of(&snap, "example.com/lib.Client");
    snap.symbols[client].supertypes = vec![Supertype {
        relation: "conforms".into(),
        ty: generic.clone(),
    }];
    snap.symbols[client].parent = Some("example.com/lib.Gone".into());

    let path = index_of(&snap, "example.com/lib/internal/store.Store.Path");
    snap.symbols[path].internal = true;
    snap.symbols[path].visibility = crate::model::Visibility::Unknown;
    snap.symbols[path]
        .ext
        .insert("nested".into(), json!({"a": [1, 2, {"b": null}], "c": "x"}));

    snap.symbols[0].kind = crate::model::Kind::Other;
    snap.symbols[0].location = None;

    snap
}
