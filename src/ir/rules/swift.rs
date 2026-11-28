//! The Swift breakage rules over the IR. They compare the public API of two snapshots. A symbol is
//! public API when it is public and every ancestor is public too (`public_symbols`), which is what
//! SwiftPM's diagnose counts. Each rule owns one breaking kind from `languages/swift/rules/breaking.txt`.
//!
//! PROTOCOL_REQUIREMENT_ADDED is not ported: the Cozo rule reports it as informational only, and the
//! IR has no severity below breaking, so it cannot be reported without a new severity.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{self, IrSymbol, SYMBOL_COLUMNS, SymbolRow};
use crate::ir::vocab::{SymbolKind, Visibility};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{
    CommonTableExpression, Expr, ExprTrait, Iden, JoinType, Order, Query, UnionType, WithClause,
    WithQuery,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// The rules of the Swift language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(PublicObjectRemoved),
        Box::new(ObjectChangedKind),
        Box::new(TypeChanged),
        Box::new(ReturnChangedType),
        Box::new(ParameterChangedType),
        Box::new(ParameterChangedRequired),
        Box::new(ConformanceRemoved),
        Box::new(EnumCaseAdded),
    ]
}

/// The recursive set of public symbols: public, with every ancestor public.
#[derive(Iden, Clone, Copy)]
enum PublicSet {
    #[iden = "public_symbol"]
    Table,
    Id,
}

/// The ids of the symbols of one snapshot that are public API. The anchor is a root (no parent);
/// each step adds a public symbol whose parent is already in the set.
fn public_ids(snapshot_id: i64) -> WithQuery {
    let mut anchor = Query::select();
    anchor
        .column(IrSymbol::Id)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .and_where(Expr::col(IrSymbol::Visibility).eq(Visibility::Public.as_str()))
        .and_where(Expr::col(IrSymbol::ParentName).is_null());
    let mut step = Query::select();
    step.column((IrSymbol::Table, IrSymbol::Id))
        .from(IrSymbol::Table)
        .join(
            JoinType::InnerJoin,
            PublicSet::Table,
            Expr::col((IrSymbol::Table, IrSymbol::ParentId))
                .equals((PublicSet::Table, PublicSet::Id)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot_id))
        .and_where(
            Expr::col((IrSymbol::Table, IrSymbol::Visibility)).eq(Visibility::Public.as_str()),
        );
    anchor.union(UnionType::Distinct, step);
    let cte = CommonTableExpression::new()
        .table_name(PublicSet::Table)
        .columns([PublicSet::Id])
        .query(anchor)
        .to_owned();

    let members = Query::select()
        .column(PublicSet::Id)
        .from(PublicSet::Table)
        .to_owned();
    Query::select()
        .columns(SYMBOL_COLUMNS)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .and_where(Expr::col(IrSymbol::Id).in_subquery(members))
        .order_by(IrSymbol::QualifiedName, Order::Asc)
        .to_owned()
        .with(WithClause::new().recursive(true).cte(cte).to_owned())
}

/// One public symbol with the facts the Swift rules compare.
#[derive(Debug, Clone)]
struct Public {
    qualified_name: String,
    /// The IR kind word, or the source kind when the kind is outside the vocabulary.
    kind: String,
    parent: Option<String>,
    file: Option<String>,
    line: Option<i64>,
    /// Written type of a symbol with no signature (a property, alias or constant). `None` when the
    /// symbol has a signature or neither a type nor a value.
    attr: Option<String>,
    /// Return type as written, when the signature names one.
    returns: Option<String>,
    params: Vec<PublicParam>,
    /// Type text of each supertype (conformance, extension, ...).
    supertypes: Vec<String>,
}

#[derive(Debug, Clone)]
struct PublicParam {
    position: i64,
    name: String,
    ty: String,
    optional: bool,
}

fn text_of(conn: &Connection, type_id: i64) -> Result<String> {
    Ok(schema::type_row(conn, type_id)?.text)
}

/// The public symbols of a snapshot, keyed by qualified name.
fn load(conn: &Connection, snapshot_id: i64) -> Result<BTreeMap<String, Public>> {
    let rows = db::fetch(conn, &public_ids(snapshot_id), SymbolRow::from_row)?;
    let mut out = BTreeMap::new();
    for row in rows {
        let signature = schema::signature_of(conn, row.id)?;
        let attr = match (&signature, row.type_id, &row.value) {
            (None, None, None) => None,
            (None, Some(ty), _) => Some(text_of(conn, ty)?),
            (None, None, Some(_)) => Some(String::new()),
            (Some(_), _, _) => None,
        };
        let returns = match signature.as_ref().and_then(|s| s.returns_type_id) {
            Some(ty) => Some(text_of(conn, ty)?),
            None => None,
        };
        let mut params = Vec::new();
        if signature.is_some() {
            for p in schema::params_of(conn, row.id)? {
                let ty = match p.type_id {
                    Some(ty) => text_of(conn, ty)?,
                    None => String::new(),
                };
                params.push(PublicParam {
                    position: p.position,
                    name: p.name,
                    ty,
                    optional: p.optional,
                });
            }
        }
        let mut supertypes = Vec::new();
        for relation in schema::relations_of(conn, row.id)? {
            supertypes.push(text_of(conn, relation.type_id)?);
        }
        let kind = row
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| row.source_kind.clone());
        out.insert(
            row.qualified_name.clone(),
            Public {
                qualified_name: row.qualified_name,
                kind,
                parent: row.parent_name,
                file: row.file,
                line: row.line,
                attr,
                returns,
                params,
                supertypes,
            },
        );
    }
    Ok(out)
}

/// Qualified names of every symbol of a snapshot, public or not.
fn all_names(conn: &Connection, snapshot_id: i64) -> Result<HashSet<String>> {
    let mut q = Query::select();
    q.column(IrSymbol::QualifiedName)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id));
    let names = db::fetch(conn, &q, |row| row.get::<_, String>(0))?;
    Ok(names.into_iter().collect())
}

/// Both public sides of a pair.
fn sides(
    conn: &Connection,
    pair: SnapshotPair,
) -> Result<(BTreeMap<String, Public>, BTreeMap<String, Public>)> {
    Ok((load(conn, pair.old)?, load(conn, pair.new)?))
}

fn finding(rule: &dyn Rule, place: &Public, vars: &[(&str, &str)]) -> Finding {
    Finding {
        rule: rule.id(),
        severity: rule.severity(),
        symbol: place.qualified_name.clone(),
        file: place.file.clone(),
        line: place.line,
        message: render(rule.message(), vars),
    }
}

/// OBJECT_REMOVED: a public symbol of the old snapshot is not
/// public API in the new one, either because it is gone or because its access was narrowed.
pub struct PublicObjectRemoved;

impl Rule for PublicObjectRemoved {
    fn id(&self) -> &'static str {
        "OBJECT_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(old
            .values()
            .filter(|before| !new.contains_key(&before.qualified_name))
            .map(|before| {
                finding(
                    self,
                    before,
                    &[("kind", &before.kind), ("symbol", &before.qualified_name)],
                )
            })
            .collect())
    }
}

/// OBJECT_CHANGED_KIND: the same public symbol now has a different declaration kind. A variable
/// becoming a constant keeps its kind family and is not breaking.
pub struct ObjectChangedKind;

impl Rule for ObjectChangedKind {
    fn id(&self) -> &'static str {
        "OBJECT_CHANGED_KIND"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed kind from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            if before.kind == after.kind || (before.kind == "Variable" && after.kind == "Constant")
            {
                continue;
            }
            out.push(finding(
                self,
                after,
                &[
                    ("symbol", name),
                    ("from", &before.kind),
                    ("to", &after.kind),
                ],
            ));
        }
        Ok(out)
    }
}

/// TYPE_CHANGED: the written type of a symbol without a signature (typealias, property, constant)
/// changed.
pub struct TypeChanged;

impl Rule for TypeChanged {
    fn id(&self) -> &'static str {
        "TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            let (Some(from), Some(to)) = (&before.attr, &after.attr) else {
                continue;
            };
            if from != to {
                out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("from", from), ("to", to)],
                ));
            }
        }
        Ok(out)
    }
}

/// RETURN_CHANGED_TYPE: a public callable's return type changed, or the return type disappeared.
pub struct ReturnChangedType;

impl Rule for ReturnChangedType {
    fn id(&self) -> &'static str {
        "RETURN_CHANGED_TYPE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its return type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let (Some(from), Some(after)) = (&before.returns, new.get(name)) else {
                continue;
            };
            match &after.returns {
                Some(to) if to != from => out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("from", from), ("to", to)],
                )),
                None => out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("from", from), ("to", "(none)")],
                )),
                _ => {}
            }
        }
        Ok(out)
    }
}

/// PARAMETER_CHANGED_TYPE: a parameter at the same position and with the same label has another type.
/// Not in the Cozo bench oracle; kept because breaking.txt lists it.
pub struct ParameterChangedType;

impl Rule for ParameterChangedType {
    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_TYPE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            for (a, b) in matched_params(before, after) {
                if a.ty != b.ty {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("symbol", name),
                            ("name", &b.name),
                            ("from", &a.ty),
                            ("to", &b.ty),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// PARAMETER_CHANGED_REQUIRED: a parameter that had a default no longer has one.
pub struct ParameterChangedRequired;

impl Rule for ParameterChangedRequired {
    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_REQUIRED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} became required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            for (a, b) in matched_params(before, after) {
                if a.optional && !b.optional {
                    out.push(finding(self, after, &[("symbol", name), ("name", &b.name)]));
                }
            }
        }
        Ok(out)
    }
}

/// The parameters present on both sides under the same position and name.
fn matched_params<'a>(
    before: &'a Public,
    after: &'a Public,
) -> Vec<(&'a PublicParam, &'a PublicParam)> {
    before
        .params
        .iter()
        .filter_map(|a| {
            after
                .params
                .iter()
                .find(|b| b.position == a.position && b.name == a.name)
                .map(|b| (a, b))
        })
        .collect()
}

/// CONFORMANCE_REMOVED: a public type no longer lists a supertype (conformance) it had.
pub struct ConformanceRemoved;

impl Rule for ConformanceRemoved {
    fn id(&self) -> &'static str {
        "CONFORMANCE_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} removed conformance to {conformance}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            let kept: BTreeSet<&String> = after.supertypes.iter().collect();
            let lost: BTreeSet<&String> = before
                .supertypes
                .iter()
                .filter(|t| !kept.contains(t))
                .collect();
            for ty in lost {
                out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("conformance", ty)],
                ));
            }
        }
        Ok(out)
    }
}

/// ENUM_CASE_ADDED: a public enum (public on both sides) gains a case the old snapshot did not have.
pub struct EnumCaseAdded;

impl Rule for EnumCaseAdded {
    fn id(&self) -> &'static str {
        "ENUM_CASE_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was added as a new enum case"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let existed = all_names(conn, pair.old)?;
        let is_enum = |side: &BTreeMap<String, Public>, name: &str| {
            side.get(name)
                .is_some_and(|p| p.kind == SymbolKind::Enum.as_str())
        };
        let mut out = Vec::new();
        for case in new.values() {
            if case.kind != SymbolKind::EnumMember.as_str()
                || existed.contains(&case.qualified_name)
            {
                continue;
            }
            let Some(parent) = case.parent.as_deref() else {
                continue;
            };
            if is_enum(&old, parent) && is_enum(&new, parent) {
                out.push(finding(
                    self,
                    case,
                    &[("kind", &case.kind), ("symbol", &case.qualified_name)],
                ));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::model::{
        Kind, Param, ParamKind, Snapshot, Supertype, Symbol, TypeRef, Visibility as Vis,
    };
    use sea_query::SqliteQueryBuilder;
    use sea_query_rusqlite::RusqliteBinder;
    use serde_json::json;

    const SWIFT: &str =
        include_str!("../../../languages/swift/fixtures/snapshots/leakdemo-swift.json");

    fn base() -> Snapshot {
        serde_json::from_str(SWIFT).unwrap()
    }

    fn ty(text: &str) -> TypeRef {
        serde_json::from_value(json!({
            "text": text, "origin": "unknown", "target": null, "args": [], "nullable": null
        }))
        .unwrap()
    }

    fn param(name: &str, text: &str, optional: bool) -> Param {
        Param {
            name: name.into(),
            kind: ParamKind::Positional,
            ty: Some(ty(text)),
            optional,
            default: None,
        }
    }

    fn sym<'a>(snap: &'a mut Snapshot, id: &str) -> &'a mut Symbol {
        snap.symbols.iter_mut().find(|s| s.id == id).unwrap()
    }

    /// Loads both sides into one database and runs the rule.
    fn run(rule: &dyn Rule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, old).unwrap();
        let new_id = load(&mut conn, new).unwrap();
        rule.check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap()
    }

    #[test]
    fn identical_swift_snapshots_give_no_findings() {
        let snap = base();
        for rule in rules() {
            assert!(run(rule.as_ref(), &snap, &snap).is_empty(), "{}", rule.id());
        }
    }

    #[test]
    fn removing_a_public_method_gives_one_removal() {
        let old = base();
        let mut new = old.clone();
        new.symbols.retain(|s| s.id != "DemoLib.Client.fetch()");
        let findings = run(&PublicObjectRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "OBJECT_REMOVED");
        assert_eq!(findings[0].symbol, "DemoLib.Client.fetch()");
        assert_eq!(
            findings[0].message,
            "public Method DemoLib.Client.fetch() was removed"
        );
    }

    #[test]
    fn narrowing_access_counts_as_a_removal() {
        let old = base();
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Client.headers()").visibility = Vis::Internal;
        let findings = run(&PublicObjectRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "DemoLib.Client.headers()");
    }

    #[test]
    fn a_public_member_of_an_internal_type_is_not_api() {
        let mut old = base();
        sym(&mut old, "DemoLib.Cache.init()").visibility = Vis::Public;
        let mut new = old.clone();
        new.symbols.retain(|s| s.id != "DemoLib.Cache.init()");
        assert!(run(&PublicObjectRemoved, &old, &new).is_empty());
    }

    #[test]
    fn changing_a_property_to_a_field_gives_one_kind_change() {
        let old = base();
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Response.status").kind = Kind::Field;
        let findings = run(&ObjectChangedKind, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Response.status changed kind from Property to Field"
        );
    }

    #[test]
    fn a_variable_becoming_a_constant_is_not_a_kind_change() {
        let mut old = base();
        sym(&mut old, "DemoLib.Response.status").kind = Kind::Variable;
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Response.status").kind = Kind::Constant;
        assert!(run(&ObjectChangedKind, &old, &new).is_empty());
    }

    #[test]
    fn changing_a_property_type_gives_one_type_change() {
        let old = base();
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Response.status").ty = Some(ty("String"));
        let findings = run(&TypeChanged, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "DemoLib.Response.status");
        assert_eq!(
            findings[0].message,
            "public DemoLib.Response.status changed its type from Int to String"
        );
    }

    #[test]
    fn changing_a_return_type_gives_one_finding() {
        let mut old = base();
        sym(&mut old, "DemoLib.Client.headers()")
            .signature
            .as_mut()
            .unwrap()
            .returns = Some(ty("[String]"));
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Client.headers()")
            .signature
            .as_mut()
            .unwrap()
            .returns = Some(ty("String"));
        let findings = run(&ReturnChangedType, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.headers() changed its return type from [String] to String"
        );
    }

    #[test]
    fn a_return_type_that_disappears_gives_one_finding() {
        let mut old = base();
        sym(&mut old, "DemoLib.Client.headers()")
            .signature
            .as_mut()
            .unwrap()
            .returns = Some(ty("[String]"));
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Client.headers()")
            .signature
            .as_mut()
            .unwrap()
            .returns = None;
        let findings = run(&ReturnChangedType, &old, &new);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.ends_with("from [String] to (none)"));
    }

    #[test]
    fn changing_a_parameter_type_gives_one_finding() {
        let mut old = base();
        sym(&mut old, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params = vec![param("transport", "Transport", false)];
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params = vec![param("transport", "Other", false)];
        let findings = run(&ParameterChangedType, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.init(transport:) parameter transport changed type from Transport to Other"
        );
    }

    #[test]
    fn a_defaulted_parameter_that_becomes_required_gives_one_finding() {
        let mut old = base();
        sym(&mut old, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params = vec![param("transport", "Transport", true)];
        let mut new = old.clone();
        sym(&mut new, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params = vec![param("transport", "Transport", false)];
        let findings = run(&ParameterChangedRequired, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.init(transport:) parameter transport became required"
        );
    }

    #[test]
    fn removing_a_conformance_gives_one_finding() {
        let mut old = base();
        sym(&mut old, "DemoLib.Response")
            .supertypes
            .push(Supertype {
                relation: "conforms".into(),
                ty: ty("Equatable"),
            });
        let new = base();
        let findings = run(&ConformanceRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Response removed conformance to Equatable"
        );
    }

    /// A public enum `DemoLib.Level` with one case `mid`. The case is added on the new side,
    /// or on both sides when `mid_existed` is set.
    fn with_enum(mid_existed: bool) -> (Snapshot, Snapshot) {
        let mut shared = base();
        let mut level = sym(&mut shared, "DemoLib.Response").clone();
        level.id = "DemoLib.Level".into();
        level.name = "Level".into();
        level.kind = Kind::Enum;
        level.parent = None;
        level.supertypes.clear();
        let mut mid = sym(&mut shared, "DemoLib.Response.status").clone();
        mid.id = "DemoLib.Level.mid".into();
        mid.name = "mid".into();
        mid.kind = Kind::EnumCase;
        mid.parent = Some("DemoLib.Level".into());
        mid.ty = None;
        mid.visibility = Vis::Public;
        shared.symbols.push(level);
        let mut old = shared.clone();
        let mut new = shared;
        if mid_existed {
            old.symbols.push(mid.clone());
        }
        new.symbols.push(mid);
        (old, new)
    }

    #[test]
    fn adding_an_enum_case_gives_one_finding() {
        let (old, new) = with_enum(false);
        let findings = run(&EnumCaseAdded, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "DemoLib.Level.mid");
        assert_eq!(
            findings[0].message,
            "public EnumMember DemoLib.Level.mid was added as a new enum case"
        );
    }

    #[test]
    fn an_existing_enum_case_gives_no_finding() {
        let (old, new) = with_enum(true);
        assert!(run(&EnumCaseAdded, &old, &new).is_empty());
    }

    #[test]
    fn the_public_set_reads_through_the_snapshot_index() {
        let conn = Connection::open_in_memory().unwrap();
        crate::ir::schema::create(&conn).unwrap();
        // EXPLAIN cannot wrap a WITH query in sea-query, so the builder's own output is prefixed.
        let (sql, values) = public_ids(1).build_rusqlite(SqliteQueryBuilder);
        let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
        let details: Vec<String> = stmt
            .query_map(&*values.as_params(), |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let joined = details.join(" | ");
        assert!(!joined.contains("SCAN ir_symbol"), "full scan: {joined}");
        assert!(
            joined.contains("ir_symbol_snapshot_visibility"),
            "plan: {joined}"
        );
    }
}
