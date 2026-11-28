//! Converts a `model::Snapshot` into the `ir_` tables. Every mapping from a snapshot word to a
//! normalised value is a function here, returning `None` when the word has no clean target; the
//! loader then leaves the normalised column NULL and keeps the raw word beside it, so nothing is
//! invented and nothing is lost.

use super::migrate;
use super::schema::{
    IrAttribute, IrModifier, IrParam, IrRelation, IrSignature, IrSnapshot, IrSymbol, IrThrows,
    IrType, IrTypeArg, IrTypeParam, IrTypeParamBound, IrUnresolved,
};
use super::vocab::{
    Modifier, Origin, ParamKind, RelationKind, SymbolKind, Visibility, VisibilityBasis,
};
use crate::model::{self, Snapshot, TypeRef};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query};
use serde::Serialize;
use std::collections::HashMap;

/// `model::Kind` to the SCIP kind. `Annotation` maps to `Attribute`; `Other` has no target.
pub fn map_kind(kind: model::Kind) -> Option<SymbolKind> {
    use model::Kind as K;
    Some(match kind {
        K::Package => SymbolKind::Package,
        K::Class => SymbolKind::Class,
        K::Interface => SymbolKind::Interface,
        K::Trait => SymbolKind::Trait,
        K::Struct => SymbolKind::Struct,
        K::Enum => SymbolKind::Enum,
        K::EnumCase => SymbolKind::EnumMember,
        K::Union => SymbolKind::Union,
        K::Protocol => SymbolKind::Protocol,
        K::Mixin => SymbolKind::Mixin,
        K::Extension => SymbolKind::Extension,
        K::TypeAlias => SymbolKind::TypeAlias,
        K::Function => SymbolKind::Function,
        K::Method => SymbolKind::Method,
        K::Constructor => SymbolKind::Constructor,
        K::Property => SymbolKind::Property,
        K::Field => SymbolKind::Field,
        K::Constant => SymbolKind::Constant,
        K::Variable => SymbolKind::Variable,
        K::Event => SymbolKind::Event,
        K::Macro => SymbolKind::Macro,
        K::Annotation => SymbolKind::Attribute,
        K::Other => return None,
    })
}

/// `model::Visibility` to the stored level. `Unknown` has no target: the row keeps NULL.
pub fn map_visibility(visibility: model::Visibility) -> Option<Visibility> {
    use model::Visibility as V;
    match visibility {
        V::Public => Some(Visibility::Public),
        V::Protected => Some(Visibility::Protected),
        V::Internal => Some(Visibility::Internal),
        V::Private => Some(Visibility::Private),
        V::Unknown => None,
    }
}

/// How the language decides visibility. The snapshot does not record this per symbol, so it is
/// set per language: Go, Python and Dart use naming; every other language here uses a keyword.
pub fn visibility_basis(language: &str) -> VisibilityBasis {
    match language {
        "go" | "python" | "dart" => VisibilityBasis::Naming,
        _ => VisibilityBasis::Keyword,
    }
}

/// `model::Origin` to the stored word. The two vocabularies are the same set of words.
pub fn map_origin(origin: model::Origin) -> Origin {
    use model::Origin as M;
    match origin {
        M::Internal => Origin::Internal,
        M::External => Origin::External,
        M::Builtin => Origin::Builtin,
        M::TypeParam => Origin::TypeParam,
        M::Unknown => Origin::Unknown,
    }
}

/// A modifier word as the snapshot spells it (`non-sealed`, `static`, ...). Returns `None` for
/// words with no normalised modifier (`const`, `pointer-receiver`, ...).
pub fn map_modifier(word: &str) -> Option<Modifier> {
    let normal = word.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    normal.parse().ok()
}

/// `model::ParamKind` to the stored kind. `Block`, `ByRef` and `Out` have no target.
pub fn map_param_kind(kind: model::ParamKind) -> Option<ParamKind> {
    use model::ParamKind as P;
    match kind {
        P::Positional => Some(ParamKind::PositionalOrKeyword),
        P::PositionalOnly => Some(ParamKind::PositionalOnly),
        P::KeywordOnly => Some(ParamKind::KeywordOnly),
        P::Variadic => Some(ParamKind::VarPositional),
        P::KeywordVariadic => Some(ParamKind::VarKeyword),
        P::Block | P::ByRef | P::Out => None,
    }
}

/// A supertype relation word. `conforms` (Swift) is an implementation; `includes` and `uses`
/// bring a module or trait into the type, which is a mix-in.
pub fn map_relation(word: &str) -> Option<RelationKind> {
    match word.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "extends" => Some(RelationKind::Extends),
        "implements" | "conforms" => Some(RelationKind::Implements),
        "permits" => Some(RelationKind::Permits),
        "mixes_in" | "includes" | "uses" => Some(RelationKind::MixesIn),
        "embeds" => Some(RelationKind::Embeds),
        _ => None,
    }
}

/// The word a model enum serialises to (`enum_case`, `positional_only`, ...).
pub fn model_word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

fn insert(conn: &Connection, stmt: &sea_query::InsertStatement) -> Result<()> {
    db::exec(conn, stmt)?;
    Ok(())
}

/// Loads one snapshot into the `ir_` tables inside one transaction and returns its `ir_snapshot`
/// id. The same database may hold many snapshots. Pending migrations are applied first.
pub fn load(conn: &mut Connection, snapshot: &Snapshot) -> Result<i64> {
    migrate::migrate(conn)?;
    let tx = conn.transaction()?;
    let snapshot_id = insert_snapshot(&tx, snapshot)?;
    for unresolved in &snapshot.unresolved {
        let mut stmt = Query::insert();
        stmt.into_table(IrUnresolved::Table)
            .columns([
                IrUnresolved::SnapshotId,
                IrUnresolved::Symbol,
                IrUnresolved::Reason,
            ])
            .values_panic([
                snapshot_id.into(),
                unresolved.symbol.clone().into(),
                unresolved.reason.clone().into(),
            ]);
        insert(&tx, &stmt)?;
    }

    // Pass 1: every symbol, without parents or types, so that forward references resolve.
    let mut ids: Vec<i64> = Vec::with_capacity(snapshot.symbols.len());
    let mut by_qualified: HashMap<&str, i64> = HashMap::new();
    for symbol in &snapshot.symbols {
        let id = insert_symbol(&tx, snapshot, snapshot_id, symbol)?;
        by_qualified.entry(symbol.id.as_str()).or_insert(id);
        ids.push(id);
    }

    // Pass 2: links to other symbols, and everything that hangs off a symbol.
    for (symbol, &id) in snapshot.symbols.iter().zip(&ids) {
        if let Some(parent) = symbol.parent.as_deref().and_then(|p| by_qualified.get(p)) {
            set_symbol_column(&tx, id, IrSymbol::ParentId, *parent)?;
        }
        if let Some(ty) = &symbol.ty {
            let type_id = insert_type(&tx, ty, &by_qualified)?;
            set_symbol_column(&tx, id, IrSymbol::TypeId, type_id)?;
        }
        insert_type_params(&tx, id, symbol, &by_qualified)?;
        insert_signature(&tx, id, symbol, &by_qualified)?;
        insert_modifiers(&tx, id, symbol)?;
        insert_relations(&tx, id, symbol, &by_qualified)?;
        insert_attributes(&tx, id, symbol)?;
    }

    tx.commit()?;
    Ok(snapshot_id)
}

fn set_symbol_column(conn: &Connection, id: i64, col: IrSymbol, value: i64) -> Result<()> {
    let mut update = Query::update();
    update
        .table(IrSymbol::Table)
        .value(col, value)
        .and_where(Expr::col(IrSymbol::Id).eq(id));
    db::exec(conn, &update)?;
    Ok(())
}

fn insert_snapshot(conn: &Connection, snapshot: &Snapshot) -> Result<i64> {
    let mut stmt = Query::insert();
    stmt.into_table(IrSnapshot::Table)
        .columns([
            IrSnapshot::Language,
            IrSnapshot::Package,
            IrSnapshot::Tool,
            IrSnapshot::ToolVersion,
            IrSnapshot::FormatVersion,
            IrSnapshot::SchemaVersion,
        ])
        .values_panic([
            snapshot.language.clone().into(),
            snapshot.package.clone().into(),
            snapshot.source.tool.clone().into(),
            snapshot.source.tool_version.clone().into(),
            snapshot.source.format_version.clone().into(),
            i64::from(snapshot.schema_version).into(),
        ]);
    insert(conn, &stmt)?;
    Ok(conn.last_insert_rowid())
}

fn insert_symbol(
    conn: &Connection,
    snapshot: &Snapshot,
    snapshot_id: i64,
    symbol: &model::Symbol,
) -> Result<i64> {
    let kind = map_kind(symbol.kind).map(|k| k.as_str().to_string());
    let visibility = map_visibility(symbol.visibility);
    let basis = visibility.map(|_| visibility_basis(&snapshot.language));
    let (file, line) = match &symbol.location {
        Some(location) => (Some(location.file.clone()), Some(i64::from(location.line))),
        None => (None, None),
    };
    let deprecation = symbol.deprecated.as_ref();
    let mut stmt = Query::insert();
    stmt.into_table(IrSymbol::Table)
        .columns([
            IrSymbol::SnapshotId,
            IrSymbol::Kind,
            IrSymbol::SourceKind,
            IrSymbol::Visibility,
            IrSymbol::SourceVisibility,
            IrSymbol::VisibilityBasis,
            IrSymbol::ParentName,
            IrSymbol::Name,
            IrSymbol::QualifiedName,
            IrSymbol::File,
            IrSymbol::Line,
            IrSymbol::Value,
            IrSymbol::Docs,
            IrSymbol::Internal,
            IrSymbol::Deprecated,
            IrSymbol::DeprecationMessage,
            IrSymbol::DeprecationSince,
            IrSymbol::DeprecationForRemoval,
        ])
        .values_panic([
            snapshot_id.into(),
            kind.into(),
            model_word(&symbol.kind).into(),
            visibility.map(|v| v.as_str().to_string()).into(),
            model_word(&symbol.visibility).into(),
            basis.map(|b| b.as_str().to_string()).into(),
            symbol.parent.clone().into(),
            symbol.name.clone().into(),
            symbol.id.clone().into(),
            file.into(),
            line.into(),
            symbol.value.clone().into(),
            symbol.docs.clone().into(),
            i64::from(symbol.internal).into(),
            i64::from(deprecation.is_some()).into(),
            deprecation.and_then(|d| d.message.clone()).into(),
            deprecation.and_then(|d| d.since.clone()).into(),
            i64::from(deprecation.is_some_and(|d| d.for_removal)).into(),
        ]);
    insert(conn, &stmt)?;
    Ok(conn.last_insert_rowid())
}

/// Writes one type reference, its arguments first, and returns the `ir_type` id. The target is
/// resolved against the symbols of this snapshot; a target outside it keeps only its name.
fn insert_type(conn: &Connection, ty: &TypeRef, by_qualified: &HashMap<&str, i64>) -> Result<i64> {
    let target_id = ty
        .target
        .as_deref()
        .and_then(|t| by_qualified.get(t).copied());
    let mut stmt = Query::insert();
    stmt.into_table(IrType::Table)
        .columns([
            IrType::Text,
            IrType::Origin,
            IrType::TargetName,
            IrType::TargetId,
            IrType::Nullable,
        ])
        .values_panic([
            ty.text.clone().into(),
            map_origin(ty.origin).as_str().into(),
            ty.target.clone().into(),
            target_id.into(),
            ty.nullable.map(i64::from).into(),
        ]);
    insert(conn, &stmt)?;
    let type_id = conn.last_insert_rowid();
    for (position, arg) in ty.args.iter().enumerate() {
        let arg_id = insert_type(conn, arg, by_qualified)?;
        let mut link = Query::insert();
        link.into_table(IrTypeArg::Table)
            .columns([IrTypeArg::TypeId, IrTypeArg::Position, IrTypeArg::ArgId])
            .values_panic([type_id.into(), (position as i64).into(), arg_id.into()]);
        insert(conn, &link)?;
    }
    Ok(type_id)
}

fn insert_type_params(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
    by_qualified: &HashMap<&str, i64>,
) -> Result<()> {
    for (position, param) in symbol.type_params.iter().enumerate() {
        let default_id = match &param.default {
            Some(ty) => Some(insert_type(conn, ty, by_qualified)?),
            None => None,
        };
        let mut stmt = Query::insert();
        stmt.into_table(IrTypeParam::Table)
            .columns([
                IrTypeParam::SymbolId,
                IrTypeParam::Position,
                IrTypeParam::Name,
                IrTypeParam::Variance,
                IrTypeParam::DefaultTypeId,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                param.name.clone().into(),
                param.variance.clone().into(),
                default_id.into(),
            ]);
        insert(conn, &stmt)?;
        let param_id = conn.last_insert_rowid();
        for (bound_position, bound) in param.bounds.iter().enumerate() {
            let type_id = insert_type(conn, bound, by_qualified)?;
            let mut link = Query::insert();
            link.into_table(IrTypeParamBound::Table)
                .columns([
                    IrTypeParamBound::TypeParamId,
                    IrTypeParamBound::Position,
                    IrTypeParamBound::TypeId,
                ])
                .values_panic([
                    param_id.into(),
                    (bound_position as i64).into(),
                    type_id.into(),
                ]);
            insert(conn, &link)?;
        }
    }
    Ok(())
}

/// The signature: returns, throws and parameters. A callable without one writes no row.
fn insert_signature(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
    by_qualified: &HashMap<&str, i64>,
) -> Result<()> {
    let Some(signature) = &symbol.signature else {
        return Ok(());
    };
    let returns_id = match &signature.returns {
        Some(ty) => Some(insert_type(conn, ty, by_qualified)?),
        None => None,
    };
    let mut stmt = Query::insert();
    stmt.into_table(IrSignature::Table)
        .columns([IrSignature::SymbolId, IrSignature::ReturnsTypeId])
        .values_panic([symbol_id.into(), returns_id.into()]);
    insert(conn, &stmt)?;

    for (position, ty) in signature.throws.iter().enumerate() {
        let type_id = insert_type(conn, ty, by_qualified)?;
        let mut stmt = Query::insert();
        stmt.into_table(IrThrows::Table)
            .columns([IrThrows::SymbolId, IrThrows::Position, IrThrows::TypeId])
            .values_panic([symbol_id.into(), (position as i64).into(), type_id.into()]);
        insert(conn, &stmt)?;
    }

    for (position, param) in signature.params.iter().enumerate() {
        let type_id = match &param.ty {
            Some(ty) => Some(insert_type(conn, ty, by_qualified)?),
            None => None,
        };
        let mut stmt = Query::insert();
        stmt.into_table(IrParam::Table)
            .columns([
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::SourceKind,
                IrParam::ParamKind,
                IrParam::TypeId,
                IrParam::Optional,
                IrParam::DefaultText,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                param.name.clone().into(),
                model_word(&param.kind).into(),
                map_param_kind(param.kind)
                    .map(|k| k.as_str().to_string())
                    .into(),
                type_id.into(),
                i64::from(param.optional).into(),
                param.default.clone().into(),
            ]);
        insert(conn, &stmt)?;
    }
    Ok(())
}

fn insert_modifiers(conn: &Connection, symbol_id: i64, symbol: &model::Symbol) -> Result<()> {
    for (position, raw) in symbol.modifiers.iter().enumerate() {
        let mut stmt = Query::insert();
        stmt.into_table(IrModifier::Table)
            .columns([
                IrModifier::SymbolId,
                IrModifier::Position,
                IrModifier::Modifier,
                IrModifier::SourceKeyword,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                map_modifier(raw).map(|m| m.as_str().to_string()).into(),
                raw.clone().into(),
            ]);
        insert(conn, &stmt)?;
    }
    Ok(())
}

fn insert_relations(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
    by_qualified: &HashMap<&str, i64>,
) -> Result<()> {
    for (position, supertype) in symbol.supertypes.iter().enumerate() {
        let type_id = insert_type(conn, &supertype.ty, by_qualified)?;
        let mut stmt = Query::insert();
        stmt.into_table(IrRelation::Table)
            .columns([
                IrRelation::SymbolId,
                IrRelation::Position,
                IrRelation::Kind,
                IrRelation::SourceRelation,
                IrRelation::TypeId,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                map_relation(&supertype.relation)
                    .map(|k| k.as_str().to_string())
                    .into(),
                supertype.relation.clone().into(),
                type_id.into(),
            ]);
        insert(conn, &stmt)?;
    }
    Ok(())
}

/// Annotations (raw, in order) and the adapter's `ext` map (one attribute per key, JSON text).
fn insert_attributes(conn: &Connection, symbol_id: i64, symbol: &model::Symbol) -> Result<()> {
    let annotations = symbol
        .annotations
        .iter()
        .map(|a| ("annotation".to_string(), a.clone()));
    let extras = symbol
        .ext
        .iter()
        .map(|(key, value)| serde_json::to_string(value).map(|text| (format!("ext.{key}"), text)))
        .collect::<Result<Vec<_>, _>>()?;
    for (key, value) in annotations.chain(extras) {
        let mut stmt = Query::insert();
        stmt.into_table(IrAttribute::Table)
            .columns([IrAttribute::SymbolId, IrAttribute::Key, IrAttribute::Value])
            .values_panic([symbol_id.into(), key.into(), value.into()]);
        insert(conn, &stmt)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::schema::{
        attributes_of, modifiers_of, params_of, relations_of, symbols_of, type_row,
    };

    const GO: &str = include_str!("../../languages/go/fixtures/snapshots/leakdemo-go.json");
    const PYTHON: &str =
        include_str!("../../languages/python/fixtures/snapshots/leakdemo-python.json");

    fn go_snapshot() -> Snapshot {
        serde_json::from_str(GO).unwrap()
    }

    fn python_snapshot() -> Snapshot {
        serde_json::from_str(PYTHON).unwrap()
    }

    fn loaded(snapshot: &Snapshot) -> (Connection, i64) {
        let mut conn = Connection::open_in_memory().unwrap();
        let id = load(&mut conn, snapshot).unwrap();
        (conn, id)
    }

    fn row_by_name(conn: &Connection, id: i64, qualified: &str) -> crate::ir::schema::SymbolRow {
        symbols_of(conn, id)
            .unwrap()
            .into_iter()
            .find(|r| r.qualified_name == qualified)
            .unwrap_or_else(|| panic!("no row {qualified}"))
    }

    #[test]
    fn kind_mapping_covers_the_model_and_names_the_gaps() {
        assert_eq!(
            map_kind(model::Kind::EnumCase),
            Some(SymbolKind::EnumMember)
        );
        assert_eq!(
            map_kind(model::Kind::Annotation),
            Some(SymbolKind::Attribute)
        );
        assert_eq!(map_kind(model::Kind::Method), Some(SymbolKind::Method));
        assert_eq!(map_kind(model::Kind::Other), None);
    }

    #[test]
    fn visibility_unknown_has_no_target() {
        assert_eq!(map_visibility(model::Visibility::Unknown), None);
        assert_eq!(
            map_visibility(model::Visibility::Internal),
            Some(Visibility::Internal)
        );
    }

    #[test]
    fn origin_mapping_is_the_same_word_set() {
        for origin in [
            model::Origin::Internal,
            model::Origin::External,
            model::Origin::Builtin,
            model::Origin::TypeParam,
            model::Origin::Unknown,
        ] {
            assert_eq!(model_word(&origin), map_origin(origin).as_str());
        }
    }

    #[test]
    fn modifier_words_normalise_or_stay_unmapped() {
        assert_eq!(map_modifier("static"), Some(Modifier::Static));
        assert_eq!(map_modifier("non-sealed"), Some(Modifier::NonSealed));
        assert_eq!(map_modifier("Override"), Some(Modifier::Override));
        assert_eq!(map_modifier("pointer-receiver"), None);
        assert_eq!(map_modifier("const"), None);
    }

    #[test]
    fn param_and_relation_words_map_or_stay_unmapped() {
        assert_eq!(
            map_param_kind(model::ParamKind::Variadic),
            Some(ParamKind::VarPositional)
        );
        assert_eq!(map_param_kind(model::ParamKind::Block), None);
        assert_eq!(map_relation("conforms"), Some(RelationKind::Implements));
        assert_eq!(map_relation("includes"), Some(RelationKind::MixesIn));
        assert_eq!(map_relation("delegates"), None);
    }

    #[test]
    fn basis_follows_the_language() {
        assert_eq!(visibility_basis("go"), VisibilityBasis::Naming);
        assert_eq!(visibility_basis("java"), VisibilityBasis::Keyword);
    }

    #[test]
    fn go_snapshot_loads_one_row_per_symbol_with_raw_words_kept() {
        let snap = go_snapshot();
        let (conn, id) = loaded(&snap);
        let header = crate::ir::schema::snapshot(&conn, id).unwrap().unwrap();
        assert_eq!(header.language, "go");
        assert_eq!(header.package, "example.com/lib");

        let rows = symbols_of(&conn, id).unwrap();
        assert_eq!(rows.len(), snap.symbols.len());

        let fetch = row_by_name(&conn, id, "example.com/lib.NewClient");
        assert_eq!(fetch.kind, Some(SymbolKind::Function));
        assert_eq!(fetch.source_kind, "function");
        assert_eq!(fetch.visibility, Some(Visibility::Public));
        assert_eq!(fetch.source_visibility, "public");
        assert_eq!(fetch.visibility_basis, Some(VisibilityBasis::Naming));
    }

    #[test]
    fn location_becomes_file_and_line_columns() {
        let mut snap = go_snapshot();
        let target = snap
            .symbols
            .iter()
            .position(|s| s.id == "example.com/lib.NewClient")
            .unwrap();
        snap.symbols[target].location = Some(model::Location {
            file: "client.go".into(),
            line: 12,
        });
        let (conn, id) = loaded(&snap);
        let row = row_by_name(&conn, id, "example.com/lib.NewClient");
        assert_eq!(row.file.as_deref(), Some("client.go"));
        assert_eq!(row.line, Some(12));
    }

    #[test]
    fn parent_links_point_at_the_containing_symbol_row() {
        let (conn, id) = loaded(&go_snapshot());
        let method = row_by_name(&conn, id, "example.com/lib.Client.Fetch");
        let parent_row = symbols_of(&conn, id)
            .unwrap()
            .into_iter()
            .find(|r| Some(r.id) == method.parent_id)
            .unwrap();
        assert_eq!(parent_row.qualified_name, "example.com/lib.Client");
        assert_eq!(
            method.parent_name.as_deref(),
            Some("example.com/lib.Client")
        );
    }

    #[test]
    fn go_pointer_receiver_is_kept_as_a_raw_word_with_no_normalised_modifier() {
        let (conn, id) = loaded(&go_snapshot());
        let rows = symbols_of(&conn, id).unwrap();
        let mut seen = 0;
        for row in &rows {
            for m in modifiers_of(&conn, row.id).unwrap() {
                if m.source_keyword == "pointer-receiver" {
                    seen += 1;
                    assert_eq!(m.modifier, None);
                }
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn python_other_kind_has_no_normalised_kind_but_keeps_its_word() {
        let (conn, id) = loaded(&python_snapshot());
        let rows = symbols_of(&conn, id).unwrap();
        assert_eq!(rows.len(), 22);
        let others: Vec<_> = rows.iter().filter(|r| r.source_kind == "other").collect();
        assert!(!others.is_empty());
        assert!(others.iter().all(|r| r.kind.is_none()));
    }

    #[test]
    fn python_supertype_becomes_an_extends_relation_with_its_type() {
        let (conn, id) = loaded(&python_snapshot());
        let rows = symbols_of(&conn, id).unwrap();
        let with_relation: Vec<_> = rows
            .iter()
            .flat_map(|r| relations_of(&conn, r.id).unwrap())
            .collect();
        assert_eq!(with_relation.len(), 1);
        assert_eq!(with_relation[0].kind, Some(RelationKind::Extends));
        assert_eq!(with_relation[0].source_relation, "extends");
        assert_eq!(
            type_row(&conn, with_relation[0].type_id).unwrap().text,
            "Protocol"
        );
    }

    #[test]
    fn unknown_visibility_keeps_null_and_the_raw_word() {
        let mut snap = go_snapshot();
        snap.symbols[0].visibility = model::Visibility::Unknown;
        let (conn, id) = loaded(&snap);
        let row = row_by_name(&conn, id, &snap.symbols[0].id);
        assert_eq!(row.visibility, None);
        assert_eq!(row.visibility_basis, None);
        assert_eq!(row.source_visibility, "unknown");
    }

    #[test]
    fn parameters_carry_kind_default_and_optional_and_keep_raw_kinds() {
        let mut snap = go_snapshot();
        let target = snap
            .symbols
            .iter()
            .position(|s| s.id == "example.com/lib.NewClient")
            .unwrap();
        let mut sig = model::Signature {
            params: vec![],
            returns: None,
            throws: vec![],
        };
        sig.params.push(model::Param {
            name: "rest".into(),
            kind: model::ParamKind::Variadic,
            ty: Some(TypeRef::text("string")),
            optional: false,
            default: None,
        });
        sig.params.push(model::Param {
            name: "cb".into(),
            kind: model::ParamKind::Block,
            ty: None,
            optional: true,
            default: Some("nil".into()),
        });
        snap.symbols[target].signature = Some(sig);
        let (conn, id) = loaded(&snap);
        let row = row_by_name(&conn, id, "example.com/lib.NewClient");
        let params = params_of(&conn, row.id).unwrap();
        assert_eq!(params.len(), 2);
        assert_eq!(params[0].param_kind, Some(ParamKind::VarPositional));
        assert_eq!(params[0].source_kind, "variadic");
        let rest_type = type_row(&conn, params[0].type_id.unwrap()).unwrap();
        assert_eq!(rest_type.text, "string");
        assert_eq!(params[0].default_text, None);
        assert!(!params[0].optional);
        assert_eq!(params[1].param_kind, None);
        assert_eq!(params[1].source_kind, "block");
        assert_eq!(params[1].type_id, None);
        assert_eq!(params[1].default_text.as_deref(), Some("nil"));
        assert!(params[1].optional);
    }

    #[test]
    fn annotations_and_extras_become_attributes_with_their_raw_value() {
        let mut snap = go_snapshot();
        snap.symbols[0].annotations = vec!["@Deprecated".into()];
        let with_ext = snap.symbols.iter().position(|s| !s.ext.is_empty()).unwrap();
        let (conn, id) = loaded(&snap);
        let attrs = attributes_of(&conn, row_by_name(&conn, id, &snap.symbols[0].id).id).unwrap();
        assert!(
            attrs
                .iter()
                .any(|a| a.key == "annotation" && a.value == "@Deprecated")
        );
        let row = row_by_name(&conn, id, &snap.symbols[with_ext].id);
        let attrs = attributes_of(&conn, row.id).unwrap();
        assert!(attrs.iter().any(|a| a.key.starts_with("ext.")));
    }

    #[test]
    fn the_modifier_list_keeps_every_raw_word_in_order() {
        let mut snap = go_snapshot();
        snap.symbols[0].modifiers = vec!["static".into(), "const".into(), "non-sealed".into()];
        let (conn, id) = loaded(&snap);
        let row = row_by_name(&conn, id, &snap.symbols[0].id);
        let mods = modifiers_of(&conn, row.id).unwrap();
        let raw: Vec<_> = mods.iter().map(|m| m.source_keyword.as_str()).collect();
        assert_eq!(raw, ["static", "const", "non-sealed"]);
        assert_eq!(mods[0].modifier, Some(Modifier::Static));
        assert_eq!(mods[1].modifier, None);
        assert_eq!(mods[2].modifier, Some(Modifier::NonSealed));
    }

    #[test]
    fn loading_applies_migrations_to_a_fresh_database() {
        let (conn, _) = loaded(&go_snapshot());
        assert_eq!(migrate::current_version(&conn).unwrap(), migrate::latest());
    }
}
