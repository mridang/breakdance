//! The Swift breakage rules over the IR. They compare the public API of two snapshots. A symbol is
//! public API when it is public and every ancestor is public too (`public_symbols`), which is what
//! SwiftPM's diagnose counts. Each rule owns one breaking kind from `languages/swift/rules/breaking.txt`.
//!
//! PROTOCOL_REQUIREMENT_ADDED is breaking for every conforming type that has no default. A default
//! supplied in an extension is not recorded in the IR, so such a case is reported as breaking too.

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
        Box::new(ClassBecameFinal),
        Box::new(MemberBecameFinal),
        Box::new(MemberBecameStatic),
        Box::new(MemberBecameInstance),
        Box::new(PropertyBecameReadonly),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ProtocolRequirementAdded),
        Box::new(TypeParameterConstraintAdded),
        Box::new(ConstantValueChanged),
        Box::new(ParameterRemoved),
        Box::new(ParameterAddedRequired),
        Box::new(ParameterChangedDefault),
        Box::new(ParameterChangedKind),
        Box::new(ParameterChangedByReference),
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
    /// Modifier keywords as written: `final`, `static`, `class`, `let`, `open`, ...
    modifiers: BTreeSet<String>,
    /// Raw value of an enum case, as source text.
    value: Option<String>,
    /// Each type parameter by name, with the text of every bound it has.
    type_params: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Debug, Clone)]
struct PublicParam {
    position: i64,
    name: String,
    ty: String,
    optional: bool,
    /// The parameter kind word the IR stores: `keyword_only`, `by_ref`, `variadic`, ...
    source_kind: String,
    /// The default expression, when the parameter has one.
    default: Option<String>,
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
                    source_kind: p.source_kind,
                    default: p.default_text,
                });
            }
        }
        let mut supertypes = Vec::new();
        for relation in schema::relations_of(conn, row.id)? {
            supertypes.push(text_of(conn, relation.type_id)?);
        }
        let modifiers: BTreeSet<String> = schema::modifiers_of(conn, row.id)?
            .into_iter()
            .map(|m| m.source_keyword)
            .collect();
        let mut type_params = BTreeMap::new();
        for param in schema::type_params_of(conn, row.id)? {
            let mut bounds = BTreeSet::new();
            for bound in schema::bounds_of(conn, param.id)? {
                bounds.insert(text_of(conn, bound)?);
            }
            type_params.insert(param.name, bounds);
        }
        let value = row.value.clone();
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
                modifiers,
                value,
                type_params,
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
/// Kept because breaking.txt lists it.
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

/// Whether the new side gained a modifier word the old side did not have.
fn gained(before: &Public, after: &Public, word: &str) -> bool {
    !before.modifiers.contains(word) && after.modifiers.contains(word)
}

/// Whether the symbol is a static member: `static`, or `class` for a type member.
fn is_static(p: &Public) -> bool {
    p.modifiers.contains("static") || p.modifiers.contains("class")
}

/// Whether the parameter is passed by reference (`inout`) or out.
fn by_reference(p: &PublicParam) -> bool {
    matches!(p.source_kind.as_str(), "by_ref" | "out")
}

fn kind_is(p: &Public, kind: SymbolKind) -> bool {
    p.kind == kind.as_str()
}

fn is_callable(p: &Public) -> bool {
    [
        SymbolKind::Function,
        SymbolKind::Method,
        SymbolKind::Constructor,
    ]
    .into_iter()
    .any(|kind| kind_is(p, kind))
}

/// Public symbols present on both sides, as (old, new).
fn pairs<'a>(
    old: &'a BTreeMap<String, Public>,
    new: &'a BTreeMap<String, Public>,
) -> Vec<(&'a Public, &'a Public)> {
    old.values()
        .filter_map(|before| new.get(&before.qualified_name).map(|after| (before, after)))
        .collect()
}

/// Pairs of callables present on both sides.
fn callable_pairs<'a>(
    old: &'a BTreeMap<String, Public>,
    new: &'a BTreeMap<String, Public>,
) -> Vec<(&'a Public, &'a Public)> {
    pairs(old, new)
        .into_iter()
        .filter(|(_, after)| is_callable(after))
        .collect()
}

/// CLASS_BECAME_FINAL: a public class gains `final`, so it can no longer be subclassed.
pub struct ClassBecameFinal;

impl Rule for ClassBecameFinal {
    fn id(&self) -> &'static str {
        "CLASS_BECAME_FINAL"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                kind_is(after, SymbolKind::Class) && gained(before, after, "final")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// MEMBER_BECAME_FINAL: a public method or property gains `final`, so it can no longer be overridden.
pub struct MemberBecameFinal;

impl Rule for MemberBecameFinal {
    fn id(&self) -> &'static str {
        "MEMBER_BECAME_FINAL"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(after, SymbolKind::Method) || kind_is(after, SymbolKind::Property))
                    && gained(before, after, "final")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// MEMBER_BECAME_STATIC: an instance method or property gains `static`, so `obj.m` stops compiling.
pub struct MemberBecameStatic;

impl Rule for MemberBecameStatic {
    fn id(&self) -> &'static str {
        "MEMBER_BECAME_STATIC"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(after, SymbolKind::Method) || kind_is(after, SymbolKind::Property))
                    && !is_static(before)
                    && is_static(after)
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// MEMBER_BECAME_INSTANCE: a static method or property loses `static`, so `Type.m` stops compiling.
pub struct MemberBecameInstance;

impl Rule for MemberBecameInstance {
    fn id(&self) -> &'static str {
        "MEMBER_BECAME_INSTANCE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became an instance member"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(after, SymbolKind::Method) || kind_is(after, SymbolKind::Property))
                    && is_static(before)
                    && !is_static(after)
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// PROPERTY_BECAME_READONLY: a public `var` becomes `let`, so assignments to it stop compiling.
pub struct PropertyBecameReadonly;

impl Rule for PropertyBecameReadonly {
    fn id(&self) -> &'static str {
        "PROPERTY_BECAME_READONLY"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became read-only"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(before, SymbolKind::Property) || kind_is(before, SymbolKind::Variable))
                    && (kind_is(after, SymbolKind::Property)
                        || kind_is(after, SymbolKind::Constant))
                    && gained(before, after, "let")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// OBJECT_VISIBILITY_NARROWED: a public symbol drops `open`, so it can no longer be subclassed or
/// overridden outside the module. Dropping `open` to `internal` or lower is a removal instead.
pub struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    fn id(&self) -> &'static str {
        "OBJECT_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} narrowed from open to public"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                before.modifiers.contains("open") && !after.modifiers.contains("open")
            })
            .map(|(_, after)| {
                finding(
                    self,
                    after,
                    &[("kind", &after.kind), ("symbol", &after.qualified_name)],
                )
            })
            .collect())
    }
}

/// PROTOCOL_REQUIREMENT_ADDED: a public protocol that exists on both sides gains a requirement. Every
/// conforming type must then implement it, unless an extension supplies a default.
pub struct ProtocolRequirementAdded;

impl Rule for ProtocolRequirementAdded {
    fn id(&self) -> &'static str {
        "PROTOCOL_REQUIREMENT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was added as a requirement of a public protocol"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let existed = all_names(conn, pair.old)?;
        let is_protocol = |side: &BTreeMap<String, Public>, name: &str| {
            side.get(name)
                .is_some_and(|p| kind_is(p, SymbolKind::Protocol))
        };
        let mut out = Vec::new();
        for req in new.values() {
            let is_requirement =
                kind_is(req, SymbolKind::Method) || kind_is(req, SymbolKind::Property);
            if !is_requirement || existed.contains(&req.qualified_name) {
                continue;
            }
            let Some(parent) = req.parent.as_deref() else {
                continue;
            };
            if is_protocol(&old, parent) && is_protocol(&new, parent) {
                out.push(finding(
                    self,
                    req,
                    &[("kind", &req.kind), ("symbol", &req.qualified_name)],
                ));
            }
        }
        Ok(out)
    }
}

/// TYPE_PARAMETER_CONSTRAINT_ADDED: a public symbol that exists on both sides gains a bound on one of
/// its type parameters. Every caller that passed a type outside the new bound no longer compiles.
pub struct TypeParameterConstraintAdded;

impl Rule for TypeParameterConstraintAdded {
    fn id(&self) -> &'static str {
        "TYPE_PARAMETER_CONSTRAINT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} type parameter {name} gained constraint {bound}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (name, bounds) in &after.type_params {
                // A parameter the old symbol did not have is a new parameter, not a new constraint.
                let Some(old_bounds) = before.type_params.get(name) else {
                    continue;
                };
                for bound in bounds.difference(old_bounds) {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("kind", &after.kind),
                            ("symbol", &after.qualified_name),
                            ("name", name),
                            ("bound", bound),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// CONSTANT_VALUE_CHANGED: an enum case keeps its name but its raw value changed.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its raw value from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(_, after)| kind_is(after, SymbolKind::EnumMember))
            .filter_map(|(before, after)| match (&before.value, &after.value) {
                (Some(from), Some(to)) if from != to => Some(finding(
                    self,
                    after,
                    &[
                        ("symbol", &after.qualified_name),
                        ("from", from),
                        ("to", to),
                    ],
                )),
                _ => None,
            })
            .collect())
    }
}

/// PARAMETER_REMOVED: a parameter position the old callable had is gone, so calls passing it fail.
pub struct ParameterRemoved;

impl Rule for ParameterRemoved {
    fn id(&self) -> &'static str {
        "PARAMETER_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in callable_pairs(&old, &new) {
            for param in &before.params {
                if !after.params.iter().any(|p| p.position == param.position) {
                    out.push(finding(
                        self,
                        after,
                        &[("symbol", &after.qualified_name), ("name", &param.name)],
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// PARAMETER_ADDED_REQUIRED: a new parameter position without a default, so existing calls fail.
pub struct ParameterAddedRequired;

impl Rule for ParameterAddedRequired {
    fn id(&self) -> &'static str {
        "PARAMETER_ADDED_REQUIRED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} gained required parameter {name}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in callable_pairs(&old, &new) {
            for param in &after.params {
                let added = !before.params.iter().any(|p| p.position == param.position);
                if added && !param.optional && param.source_kind != "variadic" {
                    out.push(finding(
                        self,
                        after,
                        &[("symbol", &after.qualified_name), ("name", &param.name)],
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// PARAMETER_CHANGED_DEFAULT: a parameter keeps its default but the default expression changed.
pub struct ParameterChangedDefault;

impl Rule for ParameterChangedDefault {
    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_DEFAULT"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} default changed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (a, b) in matched_params(before, after) {
                if let (Some(from), Some(to)) = (&a.default, &b.default)
                    && from != to
                {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("symbol", &after.qualified_name),
                            ("name", &b.name),
                            ("from", from),
                            ("to", to),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// PARAMETER_CHANGED_KIND: a parameter changed between a labelled and an unlabelled form, or to
/// variadic. Passing by reference is PARAMETER_CHANGED_BY_REFERENCE.
pub struct ParameterChangedKind;

impl Rule for ParameterChangedKind {
    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_KIND"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed kind from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (a, b) in matched_params(before, after) {
                if !by_reference(a) && !by_reference(b) && a.source_kind != b.source_kind {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("symbol", &after.qualified_name),
                            ("name", &b.name),
                            ("from", &a.source_kind),
                            ("to", &b.source_kind),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// PARAMETER_CHANGED_BY_REFERENCE: a parameter starts or stops being passed `inout`.
pub struct ParameterChangedByReference;

impl Rule for ParameterChangedByReference {
    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_BY_REFERENCE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed how it is passed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (a, b) in matched_params(before, after) {
                if by_reference(a) != by_reference(b) {
                    out.push(finding(
                        self,
                        after,
                        &[("symbol", &after.qualified_name), ("name", &b.name)],
                    ));
                }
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
        Kind, Param, ParamKind, Snapshot, Supertype, Symbol, TypeParam, TypeRef, Visibility as Vis,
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

    /// The base fixture with one symbol's modifiers replaced.
    fn with_modifiers(mut snap: Snapshot, id: &str, words: &[&str]) -> Snapshot {
        sym(&mut snap, id).modifiers = words.iter().map(|w| String::from(*w)).collect();
        snap
    }

    #[test]
    fn class_became_final_reports_the_class() {
        let mut old = base();
        sym(&mut old, "DemoLib.Client").kind = Kind::Class;
        let new = with_modifiers(old.clone(), "DemoLib.Client", &["final"]);
        let findings = run(&ClassBecameFinal, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "public DemoLib.Client became final");
    }

    #[test]
    fn member_became_final_reports_the_method() {
        let old = base();
        let new = with_modifiers(old.clone(), "DemoLib.Client.fetch()", &["final"]);
        let findings = run(&MemberBecameFinal, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.fetch() became final"
        );
    }

    #[test]
    fn member_became_static_reports_the_method() {
        let old = base();
        let new = with_modifiers(old.clone(), "DemoLib.Client.fetch()", &["static"]);
        let findings = run(&MemberBecameStatic, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.fetch() became static"
        );
    }

    #[test]
    fn member_became_instance_reports_the_static_method_that_lost_static() {
        let old = with_modifiers(base(), "DemoLib.Client.fetch()", &["static"]);
        let new = base();
        let findings = run(&MemberBecameInstance, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.fetch() became an instance member"
        );
    }

    #[test]
    fn a_var_property_becoming_let_gives_one_finding() {
        let old = with_modifiers(base(), "DemoLib.Response.status", &[]);
        let new = base();
        let findings = run(&PropertyBecameReadonly, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Response.status became read-only"
        );
    }

    #[test]
    fn an_open_method_becoming_public_gives_one_finding() {
        let old = with_modifiers(base(), "DemoLib.Client.fetch()", &["open"]);
        let new = base();
        let findings = run(&ObjectVisibilityNarrowed, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public Method DemoLib.Client.fetch() narrowed from open to public"
        );
    }

    #[test]
    fn a_new_protocol_requirement_is_a_breaking_finding() {
        let old = base();
        let mut new = base();
        let mut req = sym(&mut new, "DemoLib.Transport.send(_:)").clone();
        req.id = "DemoLib.Transport.fetch()".into();
        req.name = "fetch()".into();
        new.symbols.push(req);
        let findings = run(&ProtocolRequirementAdded, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Breaking);
        assert_eq!(findings[0].symbol, "DemoLib.Transport.fetch()");
    }

    fn with_type_param(mut snap: Snapshot, id: &str, bounds: &[&str]) -> Snapshot {
        sym(&mut snap, id).type_params = vec![TypeParam {
            name: "T".into(),
            bounds: bounds.iter().map(|b| ty(b)).collect(),
            variance: None,
            default: None,
        }];
        snap
    }

    #[test]
    fn a_type_parameter_gaining_a_bound_gives_one_finding() {
        let old = with_type_param(base(), "DemoLib.Client", &[]);
        let new = with_type_param(base(), "DemoLib.Client", &["Equatable"]);
        let findings = run(&TypeParameterConstraintAdded, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Breaking);
        assert_eq!(
            findings[0].message,
            "public Struct DemoLib.Client type parameter T gained constraint Equatable"
        );
    }

    #[test]
    fn a_type_parameter_with_an_unchanged_bound_gives_no_finding() {
        let old = with_type_param(base(), "DemoLib.Client", &["Equatable"]);
        let new = with_type_param(base(), "DemoLib.Client", &["Equatable"]);
        assert!(run(&TypeParameterConstraintAdded, &old, &new).is_empty());
    }

    #[test]
    fn an_enum_case_with_a_new_raw_value_gives_one_finding() {
        let (mut old, mut new) = with_enum(true);
        sym(&mut old, "DemoLib.Level.mid").value = Some("1".into());
        sym(&mut new, "DemoLib.Level.mid").value = Some("2".into());
        let findings = run(&ConstantValueChanged, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Level.mid changed its raw value from 1 to 2"
        );
    }

    #[test]
    fn removing_a_parameter_gives_one_finding() {
        let old = base();
        let mut new = base();
        sym(&mut new, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params
            .clear();
        let findings = run(&ParameterRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.init(transport:) parameter transport was removed"
        );
    }

    #[test]
    fn adding_a_required_parameter_gives_one_finding() {
        let old = base();
        let mut new = base();
        sym(&mut new, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params
            .push(param("retries", "Int", false));
        let findings = run(&ParameterAddedRequired, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.init(transport:) gained required parameter retries"
        );
    }

    #[test]
    fn a_changed_parameter_default_gives_one_finding() {
        let with_default = |default: &str| {
            let mut snap = base();
            sym(&mut snap, "DemoLib.Client.init(transport:)")
                .signature
                .as_mut()
                .unwrap()
                .params = vec![Param {
                default: Some(default.into()),
                optional: true,
                ..param("transport", "Transport", true)
            }];
            snap
        };
        let findings = run(
            &ParameterChangedDefault,
            &with_default("a"),
            &with_default("b"),
        );
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.init(transport:) parameter transport default changed from a to b"
        );
    }

    #[test]
    fn a_labelled_parameter_becoming_unlabelled_gives_one_finding() {
        let old = base();
        let mut new = base();
        sym(&mut new, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params[0]
            .kind = ParamKind::PositionalOnly;
        let findings = run(&ParameterChangedKind, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.init(transport:) parameter transport changed kind from keyword_only to positional_only"
        );
    }

    #[test]
    fn a_parameter_becoming_inout_gives_one_finding() {
        let old = base();
        let mut new = base();
        sym(&mut new, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params[0]
            .kind = ParamKind::ByRef;
        let findings = run(&ParameterChangedByReference, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public DemoLib.Client.init(transport:) parameter transport changed how it is passed"
        );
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
