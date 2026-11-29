//! Ruby breakage rules over the IR. Ruby callers break when a public method or constant goes
//! away, when a parameter is removed or a required one is added, when a method is narrowed to
//! protected or private, when a class becomes a module or changes its superclass, when an
//! accessor loses its writer, and when a parameter's declared type changes. A method that moved
//! to an ancestor is still callable there, so its removal from the class is not a finding.

use super::object_removed::ObjectRemoved;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{self, ParamRow, SymbolRow};
use crate::ir::vocab::{Modifier, ParamKind, SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeMap;

/// Longest superclass chain followed when looking for an inherited method.
const MAX_ANCESTORS: usize = 64;

/// The rules Ruby runs, in order.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(RubyObjectRemoved),
        Box::new(VisibilityNarrowed),
        Box::new(TypeKindChanged),
        Box::new(SuperclassChanged),
        Box::new(ParameterRemoved),
        Box::new(RequiredParameterAdded),
        Box::new(ParameterTypeChanged),
        Box::new(PropertyBecameReadonly),
        Box::new(MemberBecameStatic),
        Box::new(MemberBecameInstance),
        Box::new(ConstantValueChanged),
        Box::new(ParameterChangedDefault),
        Box::new(ParameterBecameRequired),
        Box::new(ParameterChangedKind),
        Box::new(ReturnChangedType),
        Box::new(PropertyTypeChanged),
    ]
}

/// Every symbol of one snapshot, keyed by qualified name.
type Symbols = BTreeMap<String, SymbolRow>;

fn symbols(conn: &Connection, snapshot: i64) -> Result<Symbols> {
    Ok(schema::symbols_of(conn, snapshot)?
        .into_iter()
        .map(|row| (row.qualified_name.clone(), row))
        .collect())
}

/// Each old symbol paired with the new symbol of the same qualified name.
fn matched<'a>(old: &'a Symbols, new: &'a Symbols) -> Vec<(&'a SymbolRow, &'a SymbolRow)> {
    old.values()
        .filter_map(|o| new.get(&o.qualified_name).map(|n| (o, n)))
        .collect()
}

/// A finding about `subject`, filled from its kind and name. `at` gives the file and line.
fn finding(
    rule: &dyn Rule,
    subject: &SymbolRow,
    at: &SymbolRow,
    extra: &[(&str, &str)],
) -> Finding {
    let kind = subject
        .kind
        .map(|k| k.as_str().to_string())
        .unwrap_or_else(|| subject.source_kind.clone());
    let mut vars: Vec<(&str, &str)> = vec![
        ("kind", kind.as_str()),
        ("symbol", subject.qualified_name.as_str()),
    ];
    vars.extend_from_slice(extra);
    Finding {
        rule: rule.id(),
        severity: rule.severity(),
        symbol: subject.qualified_name.clone(),
        file: at.file.clone(),
        line: at.line,
        message: render(rule.message(), &vars),
    }
}

fn callable(row: &SymbolRow) -> bool {
    matches!(row.kind, Some(SymbolKind::Method | SymbolKind::Constructor))
}

/// Access levels in order of width. Internal has no place in the order, so it is not compared.
fn rank(v: Visibility) -> Option<u8> {
    match v {
        Visibility::Public => Some(2),
        Visibility::Protected => Some(1),
        Visibility::Private => Some(0),
        Visibility::Internal => None,
    }
}

fn is_namespace(kind: SymbolKind) -> bool {
    matches!(kind, SymbolKind::Class | SymbolKind::Mixin)
}

/// The superclass recorded on a class, as its quoted name. `Object` and an empty value mean none.
fn superclass(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    let found = schema::attributes_of(conn, symbol_id)?
        .into_iter()
        .find(|a| a.key == "ext.superclass")
        .map(|a| a.value);
    Ok(found
        .and_then(|text| serde_json::from_str::<String>(&text).ok())
        .filter(|name| !name.is_empty() && name != "Object"))
}

/// The separator between a class and a member in a qualified name: `#` or `.`.
fn separator(row: &SymbolRow) -> Option<&str> {
    let parent = row.parent_name.as_deref()?;
    let rest = row.qualified_name.strip_prefix(parent)?;
    rest.strip_suffix(row.name.as_str())
}

/// True when the new snapshot still defines the member on an ancestor of its class, so the
/// method stays callable through the subclass.
fn reachable_through_ancestor(conn: &Connection, row: &SymbolRow, new: &Symbols) -> Result<bool> {
    if !matches!(row.kind, Some(SymbolKind::Method | SymbolKind::Property)) {
        return Ok(false);
    }
    let (Some(parent), Some(sep)) = (row.parent_name.as_deref(), separator(row)) else {
        return Ok(false);
    };
    let mut class = parent.to_string();
    for _ in 0..MAX_ANCESTORS {
        let Some(class_row) = new.get(&class) else {
            return Ok(false);
        };
        let Some(sup) = superclass(conn, class_row.id)? else {
            return Ok(false);
        };
        let candidate = format!("{sup}{sep}{}", row.name);
        if let Some(found) = new.get(&candidate) {
            if found.visibility != Some(Visibility::Private) {
                return Ok(true);
            }
        }
        class = sup;
    }
    Ok(false)
}

fn positional(params: &[ParamRow]) -> Vec<&ParamRow> {
    params
        .iter()
        .filter(|p| {
            matches!(
                p.param_kind,
                Some(ParamKind::PositionalOnly | ParamKind::PositionalOrKeyword)
            )
        })
        .collect()
}

fn keywords(params: &[ParamRow]) -> Vec<&ParamRow> {
    params
        .iter()
        .filter(|p| p.param_kind == Some(ParamKind::KeywordOnly))
        .collect()
}

fn has(params: &[ParamRow], kind: ParamKind) -> bool {
    params.iter().any(|p| p.param_kind == Some(kind))
}

/// Parameter names a caller can no longer pass, or whose catch-all went away.
fn removed_parameters(before: &[ParamRow], after: &[ParamRow]) -> Vec<String> {
    let mut out = Vec::new();
    let (old_pos, new_pos) = (positional(before), positional(after));
    if new_pos.len() < old_pos.len() && !has(after, ParamKind::VarPositional) {
        out.extend(old_pos[new_pos.len()..].iter().map(|p| p.name.clone()));
    }
    let new_keywords = keywords(after);
    if !has(after, ParamKind::VarKeyword) {
        for kw in keywords(before) {
            if !new_keywords.iter().any(|n| n.name == kw.name) {
                out.push(kw.name.clone());
            }
        }
    }
    for catch_all in [ParamKind::VarPositional, ParamKind::VarKeyword] {
        if has(before, catch_all) && !has(after, catch_all) {
            out.extend(
                before
                    .iter()
                    .filter(|p| p.param_kind == Some(catch_all))
                    .map(|p| p.name.clone()),
            );
        }
    }
    out
}

/// Names of required parameters the new side asks for that the old side did not require.
fn added_required(before: &[ParamRow], after: &[ParamRow]) -> Vec<String> {
    let mut out = Vec::new();
    let old_required: Vec<&ParamRow> = positional(before)
        .into_iter()
        .filter(|p| !p.optional)
        .collect();
    let new_required: Vec<&ParamRow> = positional(after)
        .into_iter()
        .filter(|p| !p.optional)
        .collect();
    if new_required.len() > old_required.len() {
        out.push(new_required[old_required.len()].name.clone());
    }
    let old_keywords = keywords(before);
    for kw in keywords(after).into_iter().filter(|p| !p.optional) {
        let was_required = old_keywords
            .iter()
            .any(|old| old.name == kw.name && !old.optional);
        if !was_required {
            out.push(kw.name.clone());
        }
    }
    out
}

/// Parameters whose declared type text differs, as (name, old type, new type). Positional
/// parameters are compared by position and only when the count is the same; keywords by name.
fn changed_types(
    conn: &Connection,
    before: &[ParamRow],
    after: &[ParamRow],
) -> Result<Vec<(String, String, String)>> {
    let mut pairs: Vec<(&ParamRow, &ParamRow)> = Vec::new();
    let (old_pos, new_pos) = (positional(before), positional(after));
    if old_pos.len() == new_pos.len() {
        pairs.extend(old_pos.into_iter().zip(new_pos));
    }
    let new_keywords = keywords(after);
    for kw in keywords(before) {
        if let Some(new) = new_keywords.iter().find(|n| n.name == kw.name) {
            pairs.push((kw, new));
        }
    }
    let mut out = Vec::new();
    for (old, new) in pairs {
        if let (Some(old_ty), Some(new_ty)) = (old.type_id, new.type_id) {
            let old_text = schema::type_row(conn, old_ty)?.text;
            let new_text = schema::type_row(conn, new_ty)?.text;
            if old_text != new_text {
                out.push((new.name.clone(), old_text, new_text));
            }
        }
    }
    Ok(out)
}

fn readonly(conn: &Connection, symbol_id: i64) -> Result<bool> {
    Ok(schema::modifiers_of(conn, symbol_id)?
        .iter()
        .any(|m| m.modifier == Some(Modifier::Readonly)))
}

/// OBJECT_REMOVED with Ruby's inheritance: a public method or property missing from its class is
/// not a removal when an ancestor in the new snapshot still defines it.
pub struct RubyObjectRemoved;

impl Rule for RubyObjectRemoved {
    fn id(&self) -> &'static str {
        "OBJECT_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        ObjectRemoved.message()
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let found = ObjectRemoved.check(conn, pair)?;
        if found.is_empty() {
            return Ok(found);
        }
        let old = symbols(conn, pair.old)?;
        let new = symbols(conn, pair.new)?;
        let mut kept = Vec::new();
        for f in found {
            let moved = match old.get(&f.symbol) {
                Some(row) => {
                    reachable_through_ancestor(conn, row, &new)?
                        || scope_twin_of(row, &new).is_some()
                }
                None => false,
            };
            if !moved {
                kept.push(f);
            }
        }
        Ok(kept)
    }
}

pub struct VisibilityNarrowed;

impl Rule for VisibilityNarrowed {
    fn id(&self) -> &'static str {
        "VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was narrowed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            let (Some(from), Some(to)) = (o.visibility, n.visibility) else {
                continue;
            };
            if let (Some(before), Some(after)) = (rank(from), rank(to)) {
                if after < before {
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("from", from.as_str()), ("to", to.as_str())],
                    ));
                }
            }
        }
        Ok(out)
    }
}

pub struct TypeKindChanged;

impl Rule for TypeKindChanged {
    fn id(&self) -> &'static str {
        "TYPE_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became a {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            let (Some(before), Some(after)) = (o.kind, n.kind) else {
                continue;
            };
            if before != after
                && is_namespace(before)
                && is_namespace(after)
                && o.visibility != Some(Visibility::Private)
            {
                out.push(finding(self, o, n, &[("to", after.as_str())]));
            }
        }
        Ok(out)
    }
}

pub struct SuperclassChanged;

impl Rule for SuperclassChanged {
    fn id(&self) -> &'static str {
        "SUPERCLASS_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed its superclass from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Class) {
                continue;
            }
            // Gaining a superclass where there was none does not change what callers can reach.
            let Some(before) = superclass(conn, o.id)? else {
                continue;
            };
            let after = superclass(conn, n.id)?;
            if after.as_deref() != Some(before.as_str()) {
                let after_text = after.unwrap_or_else(|| "none".to_string());
                out.push(finding(
                    self,
                    o,
                    n,
                    &[("from", before.as_str()), ("to", after_text.as_str())],
                ));
            }
        }
        Ok(out)
    }
}

pub struct ParameterRemoved;

impl Rule for ParameterRemoved {
    fn id(&self) -> &'static str {
        "PARAMETER_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} lost parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            let before = schema::params_of(conn, o.id)?;
            let after = schema::params_of(conn, n.id)?;
            for name in removed_parameters(&before, &after) {
                out.push(finding(self, o, n, &[("param", name.as_str())]));
            }
        }
        Ok(out)
    }
}

pub struct RequiredParameterAdded;

impl Rule for RequiredParameterAdded {
    fn id(&self) -> &'static str {
        "REQUIRED_PARAMETER_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} gained required parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            let before = schema::params_of(conn, o.id)?;
            let after = schema::params_of(conn, n.id)?;
            for name in added_required(&before, &after) {
                out.push(finding(self, o, n, &[("param", name.as_str())]));
            }
        }
        Ok(out)
    }
}

pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} changed type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            let before = schema::params_of(conn, o.id)?;
            let after = schema::params_of(conn, n.id)?;
            for (name, from, to) in changed_types(conn, &before, &after)? {
                out.push(finding(
                    self,
                    o,
                    n,
                    &[
                        ("param", name.as_str()),
                        ("from", from.as_str()),
                        ("to", to.as_str()),
                    ],
                ));
            }
        }
        Ok(out)
    }
}

pub struct PropertyBecameReadonly;

impl Rule for PropertyBecameReadonly {
    fn id(&self) -> &'static str {
        "PROPERTY_BECAME_READONLY"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became read-only"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
                continue;
            }
            if !readonly(conn, o.id)? && readonly(conn, n.id)? {
                out.push(finding(self, o, n, &[]));
            }
        }
        Ok(out)
    }
}

/// The member of the other scope with the same name: `A#m` for `A.m` and `A.m` for `A#m`. Ruby
/// names a singleton method and an instance method of one name with different separators, so a
/// method that moved between the two has no symbol under its old name in the new snapshot.
fn scope_twin_of<'a>(row: &SymbolRow, new: &'a Symbols) -> Option<&'a SymbolRow> {
    if !matches!(row.kind, Some(SymbolKind::Method | SymbolKind::Property))
        || new.contains_key(&row.qualified_name)
    {
        return None;
    }
    let parent = row.parent_name.as_deref()?;
    let other = match separator(row)? {
        "#" => ".",
        "." => "#",
        _ => return None,
    };
    new.get(&format!("{parent}{other}{}", row.name))
}

/// Public members whose scope changed, each as (old, new). `from_instance` picks the direction.
fn scope_changed<'a>(
    old: &'a Symbols,
    new: &'a Symbols,
    from_instance: bool,
) -> Vec<(&'a SymbolRow, &'a SymbolRow)> {
    let from = if from_instance { "#" } else { "." };
    old.values()
        .filter(|o| o.visibility == Some(Visibility::Public) && separator(o) == Some(from))
        .filter_map(|o| scope_twin_of(o, new).map(|n| (o, n)))
        .collect()
}

/// A public instance method or property that is now a singleton member.
pub struct MemberBecameStatic;

impl Rule for MemberBecameStatic {
    fn id(&self) -> &'static str {
        "MEMBER_BECAME_STATIC"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        Ok(scope_changed(&old, &new, true)
            .into_iter()
            .map(|(o, n)| finding(self, o, n, &[]))
            .collect())
    }
}

/// A public singleton method or property that is now an instance member.
pub struct MemberBecameInstance;

impl Rule for MemberBecameInstance {
    fn id(&self) -> &'static str {
        "MEMBER_BECAME_INSTANCE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became an instance member"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        Ok(scope_changed(&old, &new, false)
            .into_iter()
            .map(|(o, n)| finding(self, o, n, &[]))
            .collect())
    }
}

/// A public constant whose assigned value changed.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed value from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Constant) || o.visibility != Some(Visibility::Public) {
                continue;
            }
            if let (Some(from), Some(to)) = (&o.value, &n.value) {
                if from != to {
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("from", from.as_str()), ("to", to.as_str())],
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// The parameter of the same name on the other side, when there is one.
fn same_name<'a>(name: &str, after: &'a [ParamRow]) -> Option<&'a ParamRow> {
    after.iter().find(|p| p.name == name)
}

pub struct ParameterChangedDefault;

impl Rule for ParameterChangedDefault {
    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_DEFAULT"
    }

    fn severity(&self) -> Severity {
        // A new default changes what omitted arguments mean, but every existing call still
        // compiles and runs, so it is reported for review rather than counted as breaking.
        Severity::Review
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} default changed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            let before = schema::params_of(conn, o.id)?;
            let after = schema::params_of(conn, n.id)?;
            for p in &before {
                let Some(q) = same_name(&p.name, &after) else {
                    continue;
                };
                if p.optional && q.optional && p.default_text != q.default_text {
                    let from = p.default_text.as_deref().unwrap_or("none");
                    let to = q.default_text.as_deref().unwrap_or("none");
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("param", p.name.as_str()), ("from", from), ("to", to)],
                    ));
                }
            }
        }
        Ok(out)
    }
}

pub struct ParameterBecameRequired;

impl Rule for ParameterBecameRequired {
    fn id(&self) -> &'static str {
        "PARAMETER_BECAME_REQUIRED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} became required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            let before = schema::params_of(conn, o.id)?;
            let after = schema::params_of(conn, n.id)?;
            for p in &before {
                if let Some(q) = same_name(&p.name, &after) {
                    if p.optional && !q.optional {
                        out.push(finding(self, o, n, &[("param", p.name.as_str())]));
                    }
                }
            }
        }
        Ok(out)
    }
}

pub struct ParameterChangedKind;

impl Rule for ParameterChangedKind {
    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_KIND"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} changed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            let before = schema::params_of(conn, o.id)?;
            let after = schema::params_of(conn, n.id)?;
            for p in &before {
                let Some(q) = same_name(&p.name, &after) else {
                    continue;
                };
                if let (Some(from), Some(to)) = (p.param_kind, q.param_kind) {
                    if from != to {
                        out.push(finding(
                            self,
                            o,
                            n,
                            &[
                                ("param", p.name.as_str()),
                                ("from", from.as_str()),
                                ("to", to.as_str()),
                            ],
                        ));
                    }
                }
            }
        }
        Ok(out)
    }
}

/// The written return type of a method, when the signature declares one.
fn return_text(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    match schema::signature_of(conn, symbol_id)?.and_then(|s| s.returns_type_id) {
        Some(ty) => Ok(Some(schema::type_row(conn, ty)?.text)),
        None => Ok(None),
    }
}

pub struct ReturnChangedType;

impl Rule for ReturnChangedType {
    fn id(&self) -> &'static str {
        "RETURN_CHANGED_TYPE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed return type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            if let (Some(from), Some(to)) = (return_text(conn, o.id)?, return_text(conn, n.id)?) {
                if from != to {
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("from", from.as_str()), ("to", to.as_str())],
                    ));
                }
            }
        }
        Ok(out)
    }
}

pub struct PropertyTypeChanged;

impl Rule for PropertyTypeChanged {
    fn id(&self) -> &'static str {
        "PROPERTY_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
                continue;
            }
            if let (Some(a), Some(b)) = (o.type_id, n.type_id) {
                let from = schema::type_row(conn, a)?.text;
                let to = schema::type_row(conn, b)?.text;
                if from != to {
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("from", from.as_str()), ("to", to.as_str())],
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
        Kind, Param, ParamKind as ModelParam, Signature, Snapshot, Symbol, TypeRef,
        Visibility as ModelVisibility,
    };
    use serde_json::json;

    const BASE: &str =
        include_str!("../../../languages/ruby/fixtures/snapshots/leakdemo-ruby.json");

    fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
        let mut snap: Snapshot = serde_json::from_str(BASE).unwrap();
        snap.symbols = symbols;
        snap
    }

    fn class(id: &str, superclass: Option<&str>) -> Symbol {
        let mut s = Symbol::new(id, Kind::Class, id.rsplit("::").next().unwrap());
        s.visibility = ModelVisibility::Public;
        if let Some(sc) = superclass {
            s.ext.insert("superclass".into(), json!(sc));
        }
        s
    }

    fn module(id: &str) -> Symbol {
        let mut s = class(id, None);
        s.kind = Kind::Mixin;
        s
    }

    fn method(owner: &str, name: &str, vis: ModelVisibility, params: Vec<Param>) -> Symbol {
        let id = format!("{owner}#{name}");
        let mut s = Symbol::new(&id, Kind::Method, name);
        s.parent = Some(owner.into());
        s.visibility = vis;
        s.signature = Some(Signature {
            params,
            returns: None,
            throws: vec![],
        });
        s
    }

    fn param(name: &str, kind: ModelParam, optional: bool) -> Param {
        Param {
            name: name.into(),
            kind,
            ty: None,
            optional,
            default: None,
        }
    }

    fn typed(mut p: Param, text: &str) -> Param {
        p.ty = Some(TypeRef::text(text));
        p
    }

    fn property(owner: &str, name: &str, readonly: bool) -> Symbol {
        let id = format!("{owner}#{name}");
        let mut s = Symbol::new(&id, Kind::Property, name);
        s.parent = Some(owner.into());
        s.visibility = ModelVisibility::Public;
        if readonly {
            s.modifiers.push("readonly".into());
        }
        s
    }

    /// Loads both sides into one database and runs one rule on the pair.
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

    fn messages(findings: &[Finding]) -> Vec<&str> {
        findings.iter().map(|f| f.message.as_str()).collect()
    }

    #[test]
    fn narrowing_public_to_private_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "secret",
            ModelVisibility::Public,
            vec![],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "secret",
            ModelVisibility::Private,
            vec![],
        )]);
        let found = run(&VisibilityNarrowed, &old, &new);
        assert_eq!(
            messages(&found),
            ["public Method Client#secret was narrowed from public to private"]
        );
        assert_eq!(found[0].rule, "VISIBILITY_NARROWED");
    }

    #[test]
    fn narrowing_public_to_protected_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Protected,
            vec![],
        )]);
        assert_eq!(run(&VisibilityNarrowed, &old, &new).len(), 1);
    }

    #[test]
    fn widening_private_to_public_is_not_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Private,
            vec![],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![],
        )]);
        assert!(run(&VisibilityNarrowed, &old, &new).is_empty());
    }

    #[test]
    fn an_unknown_visibility_is_not_compared() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Unknown,
            vec![],
        )]);
        assert!(run(&VisibilityNarrowed, &old, &new).is_empty());
    }

    #[test]
    fn a_class_becoming_a_module_is_a_finding() {
        let old = snapshot(vec![class("Client", None)]);
        let new = snapshot(vec![module("Client")]);
        let found = run(&TypeKindChanged, &old, &new);
        assert_eq!(messages(&found), ["public Class Client became a Mixin"]);
    }

    #[test]
    fn a_module_becoming_a_class_is_a_finding() {
        let old = snapshot(vec![module("Client")]);
        let new = snapshot(vec![class("Client", None)]);
        assert_eq!(run(&TypeKindChanged, &old, &new).len(), 1);
    }

    #[test]
    fn a_changed_superclass_is_a_finding() {
        let old = snapshot(vec![class("Client", Some("Base"))]);
        let new = snapshot(vec![class("Client", Some("Other"))]);
        let found = run(&SuperclassChanged, &old, &new);
        assert_eq!(
            messages(&found),
            ["public Class Client changed its superclass from Base to Other"]
        );
    }

    #[test]
    fn a_removed_superclass_is_a_finding() {
        let old = snapshot(vec![class("Client", Some("Base"))]);
        let new = snapshot(vec![class("Client", None)]);
        let found = run(&SuperclassChanged, &old, &new);
        assert_eq!(found.len(), 1);
        assert!(found[0].message.ends_with("from Base to none"));
    }

    #[test]
    fn gaining_a_superclass_or_an_object_superclass_is_not_a_finding() {
        let old = snapshot(vec![class("Client", Some("Object"))]);
        let new = snapshot(vec![class("Client", Some("Base"))]);
        assert!(run(&SuperclassChanged, &old, &new).is_empty());
        let plain = snapshot(vec![class("Client", None)]);
        assert!(run(&SuperclassChanged, &plain, &new).is_empty());
    }

    #[test]
    fn a_removed_positional_parameter_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![
                param("a", ModelParam::Positional, false),
                param("b", ModelParam::Positional, false),
            ],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("a", ModelParam::Positional, false)],
        )]);
        let found = run(&ParameterRemoved, &old, &new);
        assert_eq!(
            messages(&found),
            ["public Method Client#run lost parameter b"]
        );
    }

    #[test]
    fn a_removed_keyword_parameter_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![
                param("x", ModelParam::Positional, false),
                param("retries", ModelParam::KeywordOnly, true),
            ],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("x", ModelParam::Positional, false)],
        )]);
        assert_eq!(
            messages(&run(&ParameterRemoved, &old, &new)),
            ["public Method Client#run lost parameter retries"]
        );
    }

    #[test]
    fn a_removed_keyword_is_fine_when_the_new_side_takes_any_keyword() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::KeywordOnly, true)],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("opts", ModelParam::KeywordVariadic, false)],
        )]);
        assert!(run(&ParameterRemoved, &old, &new).is_empty());
    }

    #[test]
    fn adding_an_optional_positional_parameter_is_not_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("a", ModelParam::Positional, false)],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![
                param("a", ModelParam::Positional, false),
                param("b", ModelParam::Positional, true),
            ],
        )]);
        assert!(run(&RequiredParameterAdded, &old, &new).is_empty());
        assert!(run(&ParameterRemoved, &old, &new).is_empty());
    }

    #[test]
    fn adding_a_required_positional_parameter_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("a", ModelParam::Positional, false)],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![
                param("a", ModelParam::Positional, false),
                param("b", ModelParam::Positional, false),
            ],
        )]);
        assert_eq!(
            messages(&run(&RequiredParameterAdded, &old, &new)),
            ["public Method Client#run gained required parameter b"]
        );
    }

    #[test]
    fn adding_a_required_keyword_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("x", ModelParam::Positional, false)],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![
                param("x", ModelParam::Positional, false),
                param("token", ModelParam::KeywordOnly, false),
            ],
        )]);
        assert_eq!(
            messages(&run(&RequiredParameterAdded, &old, &new)),
            ["public Method Client#run gained required parameter token"]
        );
    }

    #[test]
    fn adding_an_optional_keyword_is_not_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::KeywordOnly, true)],
        )]);
        assert!(run(&RequiredParameterAdded, &old, &new).is_empty());
    }

    #[test]
    fn an_optional_keyword_made_required_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::KeywordOnly, true)],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::KeywordOnly, false)],
        )]);
        assert_eq!(run(&RequiredParameterAdded, &old, &new).len(), 1);
    }

    #[test]
    fn a_changed_parameter_type_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "greet",
            ModelVisibility::Public,
            vec![typed(
                param("name", ModelParam::Positional, false),
                "Integer",
            )],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "greet",
            ModelVisibility::Public,
            vec![typed(
                param("name", ModelParam::Positional, false),
                "String",
            )],
        )]);
        assert_eq!(
            messages(&run(&ParameterTypeChanged, &old, &new)),
            ["public Method Client#greet parameter name changed type from Integer to String"]
        );
    }

    #[test]
    fn an_unchanged_parameter_type_is_not_a_finding() {
        let same = || {
            snapshot(vec![method(
                "Client",
                "greet",
                ModelVisibility::Public,
                vec![typed(
                    param("name", ModelParam::Positional, false),
                    "String",
                )],
            )])
        };
        assert!(run(&ParameterTypeChanged, &same(), &same()).is_empty());
    }

    #[test]
    fn an_accessor_losing_its_writer_is_a_finding() {
        let old = snapshot(vec![property("Client", "name", false)]);
        let new = snapshot(vec![property("Client", "name", true)]);
        assert_eq!(
            messages(&run(&PropertyBecameReadonly, &old, &new)),
            ["public Property Client#name became read-only"]
        );
    }

    #[test]
    fn a_reader_gaining_a_writer_is_not_a_finding() {
        let old = snapshot(vec![property("Client", "name", true)]);
        let new = snapshot(vec![property("Client", "name", false)]);
        assert!(run(&PropertyBecameReadonly, &old, &new).is_empty());
    }

    #[test]
    fn a_method_moved_to_the_superclass_is_not_a_removal() {
        let old = snapshot(vec![
            class("Client", None),
            method("Client", "hello", ModelVisibility::Public, vec![]),
        ]);
        let new = snapshot(vec![
            class("Base", None),
            method("Base", "hello", ModelVisibility::Public, vec![]),
            class("Client", Some("Base")),
        ]);
        assert!(run(&RubyObjectRemoved, &old, &new).is_empty());
    }

    #[test]
    fn a_method_missing_from_every_ancestor_is_a_removal() {
        let old = snapshot(vec![
            class("Client", None),
            method("Client", "hello", ModelVisibility::Public, vec![]),
        ]);
        let new = snapshot(vec![class("Base", None), class("Client", Some("Base"))]);
        let found = run(&RubyObjectRemoved, &old, &new);
        assert_eq!(messages(&found), ["public Method Client#hello was removed"]);
        assert_eq!(found[0].rule, "OBJECT_REMOVED");
    }

    #[test]
    fn a_removed_class_is_still_a_removal() {
        let old = snapshot(vec![class("Client", None)]);
        let new = snapshot(vec![]);
        assert_eq!(run(&RubyObjectRemoved, &old, &new).len(), 1);
    }

    /// A public singleton method: its id uses `.`, and it carries the `static` modifier.
    fn singleton(owner: &str, name: &str) -> Symbol {
        let mut s = method(owner, name, ModelVisibility::Public, vec![]);
        s.id = format!("{owner}.{name}");
        s.modifiers.push("static".into());
        s
    }

    fn with_default(mut p: Param, text: &str) -> Param {
        p.default = Some(text.into());
        p
    }

    fn returning(mut s: Symbol, text: &str) -> Symbol {
        s.signature.as_mut().unwrap().returns = Some(TypeRef::text(text));
        s
    }

    #[test]
    fn an_instance_method_becoming_a_singleton_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "build",
            ModelVisibility::Public,
            vec![],
        )]);
        let new = snapshot(vec![singleton("Client", "build")]);
        let found = run(&MemberBecameStatic, &old, &new);
        assert_eq!(
            messages(&found),
            ["public Method Client#build became static"]
        );
        assert_eq!(found[0].rule, "MEMBER_BECAME_STATIC");
    }

    #[test]
    fn a_singleton_becoming_an_instance_method_is_a_finding() {
        let old = snapshot(vec![singleton("Client", "build")]);
        let new = snapshot(vec![method(
            "Client",
            "build",
            ModelVisibility::Public,
            vec![],
        )]);
        assert_eq!(run(&MemberBecameInstance, &old, &new).len(), 1);
    }

    #[test]
    fn a_method_changing_scope_is_not_an_object_removal() {
        let old = snapshot(vec![method(
            "Client",
            "build",
            ModelVisibility::Public,
            vec![],
        )]);
        let new = snapshot(vec![singleton("Client", "build")]);
        assert!(run(&RubyObjectRemoved, &old, &new).is_empty());
    }

    #[test]
    fn a_public_constant_changing_its_value_is_a_finding() {
        let constant = |value: &str| {
            let mut c = Symbol::new("Client::MAX", Kind::Constant, "MAX");
            c.visibility = ModelVisibility::Public;
            c.value = Some(value.into());
            c
        };
        let old = snapshot(vec![constant("1")]);
        let new = snapshot(vec![constant("2")]);
        let found = run(&ConstantValueChanged, &old, &new);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].rule, "CONSTANT_VALUE_CHANGED");
    }

    #[test]
    fn a_parameter_default_changing_is_a_review_finding_not_a_breaking_one() {
        let with = |d: &str| {
            method(
                "Client",
                "run",
                ModelVisibility::Public,
                vec![with_default(
                    param("retries", ModelParam::Positional, true),
                    d,
                )],
            )
        };
        let old = snapshot(vec![with("1")]);
        let new = snapshot(vec![with("2")]);
        let found = run(&ParameterChangedDefault, &old, &new);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Review);
    }

    #[test]
    fn a_parameter_default_changing_is_a_finding() {
        let with = |d: &str| {
            method(
                "Client",
                "run",
                ModelVisibility::Public,
                vec![with_default(
                    param("retries", ModelParam::Positional, true),
                    d,
                )],
            )
        };
        let old = snapshot(vec![with("3")]);
        let new = snapshot(vec![with("5")]);
        let found = run(&ParameterChangedDefault, &old, &new);
        assert_eq!(
            messages(&found),
            ["public Method Client#run parameter retries default changed from 3 to 5"]
        );
    }

    #[test]
    fn an_optional_parameter_becoming_required_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::Positional, true)],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::Positional, false)],
        )]);
        let found = run(&ParameterBecameRequired, &old, &new);
        assert_eq!(
            messages(&found),
            ["public Method Client#run parameter retries became required"]
        );
    }

    #[test]
    fn a_positional_parameter_becoming_a_keyword_is_a_finding() {
        let old = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::Positional, false)],
        )]);
        let new = snapshot(vec![method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![param("retries", ModelParam::KeywordOnly, false)],
        )]);
        assert_eq!(run(&ParameterChangedKind, &old, &new).len(), 1);
    }

    #[test]
    fn a_return_type_changing_is_a_finding() {
        let old = snapshot(vec![returning(
            method("Client", "name", ModelVisibility::Public, vec![]),
            "String",
        )]);
        let new = snapshot(vec![returning(
            method("Client", "name", ModelVisibility::Public, vec![]),
            "Integer",
        )]);
        assert_eq!(run(&ReturnChangedType, &old, &new).len(), 1);
    }

    #[test]
    fn a_property_type_changing_is_a_finding() {
        let typed = |ty: &str| {
            let mut p = property("Client", "name", false);
            p.ty = Some(TypeRef::text(ty));
            p
        };
        let old = snapshot(vec![typed("String")]);
        let new = snapshot(vec![typed("Integer")]);
        assert_eq!(run(&PropertyTypeChanged, &old, &new).len(), 1);
    }

    #[test]
    fn ruby_runs_each_rule_once_with_a_unique_id() {
        let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len());
        assert_eq!(ids.iter().filter(|id| **id == "OBJECT_REMOVED").count(), 1);
    }
}
