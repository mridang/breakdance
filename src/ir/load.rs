//! Converts a `model::Snapshot` into the `ir_` tables. Every mapping from a snapshot word to a
//! normalised value is a function here, returning `None` when the word has no clean target; the
//! loader then keeps the raw word (on the symbol row, or in `ir_attribute`) and nothing is
//! invented.

use super::schema::{self, IrAttribute, IrModifier, IrParam, IrRelation, IrSnapshot, IrSymbol};
use super::vocab::{Modifier, ParamKind, RelationKind, SymbolKind, Visibility, VisibilityBasis};
use crate::model::{self, Snapshot};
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
fn model_word<T: Serialize>(value: &T) -> String {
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
/// id. The same connection may hold many snapshots.
pub fn load(conn: &mut Connection, snapshot: &Snapshot) -> Result<i64> {
    schema::create(conn)?;
    let tx = conn.transaction()?;
    let snapshot_id = insert_snapshot(&tx, snapshot)?;

    // Pass 1: every symbol, without parents, so that forward references resolve.
    let mut ids: Vec<i64> = Vec::with_capacity(snapshot.symbols.len());
    let mut by_qualified: HashMap<&str, i64> = HashMap::new();
    for symbol in &snapshot.symbols {
        let id = insert_symbol(&tx, snapshot, snapshot_id, symbol)?;
        by_qualified.entry(symbol.id.as_str()).or_insert(id);
        ids.push(id);
    }

    // Pass 2: parents, supertypes, modifiers, parameters and attributes.
    for (symbol, &id) in snapshot.symbols.iter().zip(&ids) {
        if let Some(parent) = &symbol.parent {
            match by_qualified.get(parent.as_str()) {
                Some(&parent_id) => {
                    let mut update = Query::update();
                    update
                        .table(IrSymbol::Table)
                        .value(IrSymbol::ParentId, parent_id)
                        .and_where(Expr::col(IrSymbol::Id).eq(id));
                    db::exec(&tx, &update)?;
                }
                None => insert_attribute(&tx, id, "parent_ref", parent)?,
            }
        }
        insert_modifiers(&tx, id, symbol)?;
        insert_params(&tx, id, symbol)?;
        insert_relations(&tx, id, symbol, &by_qualified)?;
        insert_extras(&tx, id, symbol)?;
    }

    tx.commit()?;
    Ok(snapshot_id)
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
    let mut stmt = Query::insert();
    stmt.into_table(IrSymbol::Table)
        .columns([
            IrSymbol::SnapshotId,
            IrSymbol::Kind,
            IrSymbol::SourceKind,
            IrSymbol::Visibility,
            IrSymbol::SourceVisibility,
            IrSymbol::VisibilityBasis,
            IrSymbol::ParentId,
            IrSymbol::Name,
            IrSymbol::QualifiedName,
            IrSymbol::File,
            IrSymbol::Line,
        ])
        .values_panic([
            snapshot_id.into(),
            kind.into(),
            model_word(&symbol.kind).into(),
            visibility.map(|v| v.as_str().to_string()).into(),
            model_word(&symbol.visibility).into(),
            basis.map(|b| b.as_str().to_string()).into(),
            Option::<i64>::None.into(),
            symbol.name.clone().into(),
            symbol.id.clone().into(),
            file.into(),
            line.into(),
        ]);
    insert(conn, &stmt)?;
    Ok(conn.last_insert_rowid())
}

fn insert_attribute(conn: &Connection, symbol_id: i64, key: &str, value: &str) -> Result<()> {
    let mut stmt = Query::insert();
    stmt.into_table(IrAttribute::Table)
        .columns([IrAttribute::SymbolId, IrAttribute::Key, IrAttribute::Value])
        .values_panic([symbol_id.into(), key.into(), value.into()]);
    insert(conn, &stmt)
}

fn insert_modifiers(conn: &Connection, symbol_id: i64, symbol: &model::Symbol) -> Result<()> {
    let mut position = 0i64;
    for raw in &symbol.modifiers {
        match map_modifier(raw) {
            Some(modifier) => {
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
                        position.into(),
                        modifier.as_str().into(),
                        raw.clone().into(),
                    ]);
                insert(conn, &stmt)?;
                position += 1;
            }
            None => insert_attribute(conn, symbol_id, "unmapped_modifier", raw)?,
        }
    }
    Ok(())
}

fn insert_params(conn: &Connection, symbol_id: i64, symbol: &model::Symbol) -> Result<()> {
    let Some(signature) = &symbol.signature else {
        return Ok(());
    };
    for (position, param) in signature.params.iter().enumerate() {
        let position = position as i64;
        let mut stmt = Query::insert();
        stmt.into_table(IrParam::Table)
            .columns([
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::TypeText,
                IrParam::ParamKind,
                IrParam::HasDefault,
            ])
            .values_panic([
                symbol_id.into(),
                position.into(),
                param.name.clone().into(),
                param.ty.as_ref().map(|t| t.text.clone()).into(),
                map_param_kind(param.kind)
                    .map(|k| k.as_str().to_string())
                    .into(),
                // An optional parameter can be omitted, which is what a default does for callers.
                (param.default.is_some() || param.optional).into(),
            ]);
        insert(conn, &stmt)?;
        if map_param_kind(param.kind).is_none() {
            let raw = model_word(&param.kind);
            insert_attribute(conn, symbol_id, &format!("param.{position}.kind"), &raw)?;
        }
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
        let target = supertype
            .ty
            .target
            .as_deref()
            .and_then(|t| by_qualified.get(t).copied());
        let mut stmt = Query::insert();
        stmt.into_table(IrRelation::Table)
            .columns([
                IrRelation::SymbolId,
                IrRelation::Position,
                IrRelation::Kind,
                IrRelation::SourceRelation,
                IrRelation::ToName,
                IrRelation::ToId,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                map_relation(&supertype.relation)
                    .map(|k| k.as_str().to_string())
                    .into(),
                supertype.relation.clone().into(),
                supertype.ty.text.clone().into(),
                target.into(),
            ]);
        insert(conn, &stmt)?;
    }
    Ok(())
}

/// Fields with no column: the internal flag, annotations, and the adapter's `ext` map.
fn insert_extras(conn: &Connection, symbol_id: i64, symbol: &model::Symbol) -> Result<()> {
    if symbol.internal {
        insert_attribute(conn, symbol_id, "internal", "true")?;
    }
    for annotation in &symbol.annotations {
        insert_attribute(conn, symbol_id, "annotation", annotation)?;
    }
    for (key, value) in &symbol.ext {
        let text = serde_json::to_string(value)?;
        insert_attribute(conn, symbol_id, &format!("ext.{key}"), &text)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::schema::{attributes_of, modifiers_of, params_of, relations_of, symbols_of};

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

    fn row_by_name(conn: &Connection, id: i64, qualified: &str) -> schema::SymbolRow {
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
        let header = schema::snapshot(&conn, id).unwrap().unwrap();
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
    }

    #[test]
    fn go_pointer_receiver_is_kept_as_an_attribute_not_a_modifier() {
        let (conn, id) = loaded(&go_snapshot());
        let rows = symbols_of(&conn, id).unwrap();
        let mut found = Vec::new();
        for row in &rows {
            for attr in attributes_of(&conn, row.id).unwrap() {
                if attr.key == "unmapped_modifier" {
                    found.push(attr.value);
                }
            }
            assert!(
                modifiers_of(&conn, row.id)
                    .unwrap()
                    .iter()
                    .all(|m| m.source_keyword != "pointer-receiver")
            );
        }
        assert!(found.iter().all(|v| v == "pointer-receiver"));
        assert!(!found.is_empty());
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
    fn python_supertype_becomes_an_extends_relation() {
        let (conn, id) = loaded(&python_snapshot());
        let rows = symbols_of(&conn, id).unwrap();
        let with_relation: Vec<_> = rows
            .iter()
            .flat_map(|r| relations_of(&conn, r.id).unwrap())
            .collect();
        assert_eq!(with_relation.len(), 1);
        assert_eq!(with_relation[0].kind, Some(RelationKind::Extends));
        assert_eq!(with_relation[0].source_relation, "extends");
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
    fn parameters_carry_kind_default_and_unmapped_kinds_as_attributes() {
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
            ty: Some(model::TypeRef::text("string")),
            optional: false,
            default: None,
        });
        sig.params.push(model::Param {
            name: "cb".into(),
            kind: model::ParamKind::Block,
            ty: None,
            optional: false,
            default: Some("nil".into()),
        });
        snap.symbols[target].signature = Some(sig);
        let (conn, id) = loaded(&snap);
        let row = row_by_name(&conn, id, "example.com/lib.NewClient");
        let params = params_of(&conn, row.id).unwrap();
        assert_eq!(params.len(), 2);
        assert_eq!(params[0].param_kind, Some(ParamKind::VarPositional));
        assert_eq!(params[0].type_text.as_deref(), Some("string"));
        assert!(!params[0].has_default);
        assert_eq!(params[1].param_kind, None);
        assert!(params[1].has_default);
        let attrs = attributes_of(&conn, row.id).unwrap();
        assert!(
            attrs
                .iter()
                .any(|a| a.key == "param.1.kind" && a.value == "block")
        );
    }

    #[test]
    fn snapshot_extras_become_attributes_with_their_raw_value() {
        let snap = go_snapshot();
        let with_ext = snap.symbols.iter().position(|s| !s.ext.is_empty()).unwrap();
        let (conn, id) = loaded(&snap);
        let row = row_by_name(&conn, id, &snap.symbols[with_ext].id);
        let attrs = attributes_of(&conn, row.id).unwrap();
        assert!(attrs.iter().any(|a| a.key.starts_with("ext.")));
    }
}
