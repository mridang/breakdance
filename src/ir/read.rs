//! The inverse of `load`: rebuilds a `model::Snapshot` from the `ir_` tables. Every field comes
//! back from its raw word or its type row, so a snapshot loaded and read back is equal to the
//! original. `ir check` reads both sides this way.

use super::schema::{self, ParamRow, SymbolRow, TypeRow};
use crate::model::{
    Deprecation, Location, Param, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeParam,
    TypeRef, Unresolved,
};
use anyhow::{Context, Result, bail};
use rusqlite::Connection;
use serde::de::DeserializeOwned;

/// Parses a stored raw word back into the model enum it was written from.
fn from_word<T: DeserializeOwned>(word: &str) -> Result<T> {
    serde_json::from_value(serde_json::Value::String(word.to_string()))
        .with_context(|| format!("unknown model word {word:?}"))
}

/// One type reference, with its arguments read recursively.
pub fn type_ref(conn: &Connection, type_id: i64) -> Result<TypeRef> {
    let row: TypeRow = schema::type_row(conn, type_id)?;
    let args = schema::type_args_of(conn, type_id)?
        .into_iter()
        .map(|arg| type_ref(conn, arg))
        .collect::<Result<Vec<_>>>()?;
    Ok(TypeRef {
        text: row.text,
        origin: from_word(row.origin.as_str())?,
        target: row.target_name,
        args,
        nullable: row.nullable,
    })
}

fn optional_type(conn: &Connection, type_id: Option<i64>) -> Result<Option<TypeRef>> {
    type_id.map(|id| type_ref(conn, id)).transpose()
}

fn param(conn: &Connection, row: ParamRow) -> Result<Param> {
    Ok(Param {
        name: row.name,
        kind: from_word(&row.source_kind)?,
        ty: optional_type(conn, row.type_id)?,
        optional: row.optional,
        default: row.default_text,
    })
}

fn signature(conn: &Connection, symbol_id: i64) -> Result<Option<Signature>> {
    let Some(row) = schema::signature_of(conn, symbol_id)? else {
        return Ok(None);
    };
    let params = schema::params_of(conn, symbol_id)?
        .into_iter()
        .map(|p| param(conn, p))
        .collect::<Result<Vec<_>>>()?;
    let throws = schema::throws_of(conn, symbol_id)?
        .into_iter()
        .map(|t| type_ref(conn, t))
        .collect::<Result<Vec<_>>>()?;
    Ok(Some(Signature {
        params,
        returns: optional_type(conn, row.returns_type_id)?,
        throws,
    }))
}

fn type_params(conn: &Connection, symbol_id: i64) -> Result<Vec<TypeParam>> {
    schema::type_params_of(conn, symbol_id)?
        .into_iter()
        .map(|tp| {
            let bounds = schema::bounds_of(conn, tp.id)?
                .into_iter()
                .map(|b| type_ref(conn, b))
                .collect::<Result<Vec<_>>>()?;
            Ok(TypeParam {
                name: tp.name,
                bounds,
                variance: tp.variance,
                default: optional_type(conn, tp.default_type_id)?,
            })
        })
        .collect()
}

fn supertypes(conn: &Connection, symbol_id: i64) -> Result<Vec<Supertype>> {
    schema::relations_of(conn, symbol_id)?
        .into_iter()
        .map(|r| {
            Ok(Supertype {
                relation: r.source_relation,
                ty: type_ref(conn, r.type_id)?,
            })
        })
        .collect()
}

fn deprecation(row: &SymbolRow) -> Option<Deprecation> {
    row.deprecated.then(|| Deprecation {
        message: row.deprecation_message.clone(),
        since: row.deprecation_since.clone(),
        for_removal: row.deprecation_for_removal,
    })
}

fn symbol(conn: &Connection, row: &SymbolRow) -> Result<Symbol> {
    let attributes = schema::attributes_of(conn, row.id)?;
    let annotations = attributes
        .iter()
        .filter(|a| a.key == "annotation")
        .map(|a| a.value.clone())
        .collect();
    let mut ext = std::collections::BTreeMap::new();
    for attr in attributes.iter().filter(|a| a.key.starts_with("ext.")) {
        let value = serde_json::from_str(&attr.value)
            .with_context(|| format!("ext value of {} is not JSON", attr.key))?;
        ext.insert(attr.key["ext.".len()..].to_string(), value);
    }
    let location = match (&row.file, row.line) {
        (Some(file), Some(line)) => Some(Location {
            file: file.clone(),
            line: u32::try_from(line).context("line out of range")?,
        }),
        (None, None) => None,
        _ => bail!(
            "symbol {} has a file without a line or the reverse",
            row.qualified_name
        ),
    };
    let modifiers = schema::modifiers_of(conn, row.id)?
        .into_iter()
        .map(|m| m.source_keyword)
        .collect();
    Ok(Symbol {
        id: row.qualified_name.clone(),
        kind: from_word(&row.source_kind)?,
        name: row.name.clone(),
        parent: row.parent_name.clone(),
        visibility: from_word(&row.source_visibility)?,
        modifiers,
        type_params: type_params(conn, row.id)?,
        supertypes: supertypes(conn, row.id)?,
        signature: signature(conn, row.id)?,
        ty: optional_type(conn, row.type_id)?,
        value: row.value.clone(),
        deprecated: deprecation(row),
        internal: row.internal,
        docs: row.docs.clone(),
        annotations,
        location,
        ext,
    })
}

/// Rebuilds the snapshot with the given `ir_snapshot` id.
pub fn snapshot(conn: &Connection, snapshot_id: i64) -> Result<Snapshot> {
    let header = schema::snapshot(conn, snapshot_id)?
        .with_context(|| format!("no snapshot {snapshot_id} in this database"))?;
    let symbols = schema::symbols_of(conn, snapshot_id)?
        .iter()
        .map(|row| symbol(conn, row))
        .collect::<Result<Vec<_>>>()?;
    let unresolved = schema::unresolved_of(conn, snapshot_id)?
        .into_iter()
        .map(|u| Unresolved {
            symbol: u.symbol,
            reason: u.reason,
        })
        .collect();
    Ok(Snapshot {
        schema_version: u32::try_from(header.schema_version).context("schema version")?,
        language: header.language,
        package: header.package,
        source: SourceInfo {
            tool: header.tool,
            tool_version: header.tool_version,
            format_version: header.format_version,
        },
        symbols,
        unresolved,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::model::{Location, Origin, Param, ParamKind, Signature, Supertype, TypeParam};
    use crate::store::db;
    use sea_query::{Alias, Asterisk, Expr, Func, Query};
    use serde_json::json;

    const GO: &str = include_str!("../../languages/go/fixtures/snapshots/leakdemo-go.json");
    const GO_HTML: &str =
        include_str!("../../languages/go/fixtures/snapshots/leakdemo-go-html.json");
    const PYTHON: &str =
        include_str!("../../languages/python/fixtures/snapshots/leakdemo-python.json");

    fn parse(text: &str) -> Snapshot {
        serde_json::from_str(text).unwrap()
    }

    /// Loads a snapshot into a fresh database and reads it back.
    fn round_trip(snapshot: &Snapshot) -> Snapshot {
        let mut conn = Connection::open_in_memory().unwrap();
        let id = load(&mut conn, snapshot).unwrap();
        snapshot_of(&conn, id)
    }

    fn snapshot_of(conn: &Connection, id: i64) -> Snapshot {
        super::snapshot(conn, id).unwrap()
    }

    fn rows(conn: &Connection, table: &str) -> i64 {
        let mut q = Query::select();
        q.expr(Func::count(Expr::col(Asterisk)))
            .from(Alias::new(table));
        db::fetch_one(conn, &q, |row| row.get::<_, i64>(0))
            .unwrap()
            .unwrap()
    }

    /// Every type reference of a snapshot, nested arguments included.
    fn type_refs(snap: &Snapshot) -> usize {
        fn one(t: &TypeRef) -> usize {
            1 + t.args.iter().map(one).sum::<usize>()
        }
        let mut n = 0;
        for s in &snap.symbols {
            n += s.ty.iter().map(one).sum::<usize>();
            n += s.supertypes.iter().map(|x| one(&x.ty)).sum::<usize>();
            for tp in &s.type_params {
                n += tp.bounds.iter().map(one).sum::<usize>();
                n += tp.default.iter().map(one).sum::<usize>();
            }
            if let Some(sig) = &s.signature {
                n += sig.returns.iter().map(one).sum::<usize>();
                n += sig.throws.iter().map(one).sum::<usize>();
                n += sig
                    .params
                    .iter()
                    .filter_map(|p| p.ty.as_ref())
                    .map(one)
                    .sum::<usize>();
            }
        }
        n
    }

    /// Every field of the snapshot has its rows: one row per item, counted per table.
    fn assert_counts(conn: &Connection, snap: &Snapshot) {
        let symbols = &snap.symbols;
        let sigs = || symbols.iter().filter_map(|s| s.signature.as_ref());
        assert_eq!(rows(conn, "ir_snapshot"), 1);
        assert_eq!(rows(conn, "ir_symbol"), symbols.len() as i64);
        assert_eq!(
            rows(conn, "ir_modifier"),
            symbols.iter().map(|s| s.modifiers.len()).sum::<usize>() as i64
        );
        assert_eq!(
            rows(conn, "ir_relation"),
            symbols.iter().map(|s| s.supertypes.len()).sum::<usize>() as i64
        );
        assert_eq!(rows(conn, "ir_signature"), sigs().count() as i64);
        assert_eq!(
            rows(conn, "ir_param"),
            sigs().map(|sig| sig.params.len()).sum::<usize>() as i64
        );
        assert_eq!(
            rows(conn, "ir_throws"),
            sigs().map(|sig| sig.throws.len()).sum::<usize>() as i64
        );
        assert_eq!(
            rows(conn, "ir_type_param"),
            symbols.iter().map(|s| s.type_params.len()).sum::<usize>() as i64
        );
        assert_eq!(
            rows(conn, "ir_type_param_bound"),
            symbols
                .iter()
                .flat_map(|s| &s.type_params)
                .map(|tp| tp.bounds.len())
                .sum::<usize>() as i64
        );
        assert_eq!(rows(conn, "ir_type"), type_refs(snap) as i64);
        assert_eq!(
            rows(conn, "ir_attribute"),
            symbols
                .iter()
                .map(|s| s.annotations.len() + s.ext.len())
                .sum::<usize>() as i64
        );
        assert_eq!(rows(conn, "ir_unresolved"), snap.unresolved.len() as i64);
    }

    #[test]
    fn the_go_fixture_round_trips_exactly() {
        let snap = parse(GO);
        assert_eq!(round_trip(&snap), snap);
    }

    #[test]
    fn the_go_html_fixture_round_trips_exactly() {
        let snap = parse(GO_HTML);
        assert_eq!(round_trip(&snap), snap);
    }

    #[test]
    fn the_python_fixture_round_trips_exactly() {
        let snap = parse(PYTHON);
        assert_eq!(round_trip(&snap), snap);
    }

    #[test]
    fn the_fixtures_fill_every_table_with_one_row_per_item() {
        for text in [GO, PYTHON] {
            let snap = parse(text);
            let mut conn = Connection::open_in_memory().unwrap();
            load(&mut conn, &snap).unwrap();
            assert_counts(&conn, &snap);
        }
    }

    #[test]
    fn two_snapshots_in_one_database_read_back_separately() {
        let go = parse(GO);
        let python = parse(PYTHON);
        let mut conn = Connection::open_in_memory().unwrap();
        let go_id = load(&mut conn, &go).unwrap();
        let python_id = load(&mut conn, &python).unwrap();
        assert_ne!(go_id, python_id);
        assert_eq!(snapshot_of(&conn, go_id), go);
        assert_eq!(snapshot_of(&conn, python_id), python);
    }

    #[test]
    fn a_snapshot_id_that_is_not_in_the_database_is_an_error() {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::ir::migrate::migrate(&mut conn).unwrap();
        let err = super::snapshot(&conn, 7).unwrap_err().to_string();
        assert!(err.contains("no snapshot 7"), "{err}");
    }

    fn named(text: &str) -> TypeRef {
        TypeRef::text(text)
    }

    fn index_of(snap: &Snapshot, id: &str) -> usize {
        snap.symbols
            .iter()
            .position(|s| s.id == id)
            .unwrap_or_else(|| panic!("no symbol {id}"))
    }

    /// A snapshot that uses every field the model has, beyond what the fixtures carry.
    fn rich() -> Snapshot {
        let mut snap = parse(GO);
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

        let fetch = index_of(&snap, "example.com/lib.Client.Fetch");
        snap.symbols[fetch].docs = Some("Fetch returns the response.".into());
        snap.symbols[fetch].deprecated = Some(Deprecation {
            message: Some("use Do".into()),
            since: Some("v1.2".into()),
            for_removal: true,
        });
        snap.symbols[fetch].annotations = vec!["@Cached(ttl=5)".into(), "@Audit".into()];
        snap.symbols[fetch].location = Some(Location {
            file: "client.go".into(),
            line: 7,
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

    #[test]
    fn a_snapshot_that_uses_every_field_round_trips_exactly() {
        let snap = rich();
        assert_eq!(round_trip(&snap), snap);
    }

    #[test]
    fn a_rich_snapshot_fills_each_table_it_touches() {
        let snap = rich();
        let mut conn = Connection::open_in_memory().unwrap();
        load(&mut conn, &snap).unwrap();
        assert_counts(&conn, &snap);
    }

    #[test]
    fn a_type_arg_keeps_its_position_target_and_nullability() {
        let back = round_trip(&rich());
        let fetch = &back.symbols[index_of(&back, "example.com/lib.Client.Fetch")];
        let returns = fetch.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(returns.text, "List[*Response]");
        assert_eq!(returns.args.len(), 1);
        assert_eq!(
            returns.args[0].target.as_deref(),
            Some("example.com/lib.Response")
        );
        assert_eq!(returns.args[0].nullable, Some(true));
    }
}
