//! The PHP breakage rules: the 26 kinds in `languages/php/rules/breaking.txt`, each a Roave
//! BackwardCompatibility detector, ported from the Cozo rules to typed reads of the IR. A rule
//! compares one symbol, matched by qualified name, between the old and the new snapshot, and reads
//! only the normalised columns and the raw words the IR keeps beside them.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{
    attributes_of, modifiers_of, params_of, relations_of, signature_of, symbols_of, type_row,
};
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Id, message template and check of every PHP rule, in the order `breaking.txt` lists them.
const RULES: &[(&str, &str, Check)] = &[
    (
        "ANCESTOR_REMOVED",
        "{symbol} no longer has the ancestor {detail}",
        Check::AncestorRemoved,
    ),
    (
        "CLASS_BECAME_ABSTRACT",
        "class {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Class,
            modifier: Modifier::Abstract,
        },
    ),
    (
        "CLASS_BECAME_FINAL",
        "class {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Class,
            modifier: Modifier::Final,
        },
    ),
    (
        "CLASS_BECAME_INTERFACE",
        "class {symbol} became an {detail}",
        Check::KindChanged {
            from: SymbolKind::Class,
            to: SymbolKind::Interface,
        },
    ),
    (
        "CLASS_BECAME_TRAIT",
        "class {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Class,
            to: SymbolKind::Trait,
        },
    ),
    (
        "CLASS_BECAME_INTERNAL",
        "{symbol} became {detail}",
        Check::BecameInternal(Group::ClassLike),
    ),
    (
        "INTERFACE_BECAME_CLASS",
        "interface {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Interface,
            to: SymbolKind::Class,
        },
    ),
    (
        "INTERFACE_BECAME_TRAIT",
        "interface {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Interface,
            to: SymbolKind::Trait,
        },
    ),
    (
        "TRAIT_BECAME_CLASS",
        "trait {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Trait,
            to: SymbolKind::Class,
        },
    ),
    (
        "TRAIT_BECAME_INTERFACE",
        "trait {symbol} became an {detail}",
        Check::KindChanged {
            from: SymbolKind::Trait,
            to: SymbolKind::Interface,
        },
    ),
    (
        "CONSTANT_VALUE_CHANGED",
        "constant {symbol} changed value: {detail}",
        Check::ConstantValueChanged,
    ),
    (
        "CONSTANT_BECAME_FINAL",
        "constant {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Constant,
            modifier: Modifier::Final,
        },
    ),
    (
        "CONSTANT_VISIBILITY_REDUCED",
        "constant {symbol} visibility reduced: {detail}",
        Check::VisibilityReduced(SymbolKind::Constant),
    ),
    (
        "PROPERTY_BECAME_INTERNAL",
        "{symbol} became {detail}",
        Check::BecameInternal(Group::Property),
    ),
    (
        "PROPERTY_BECAME_READONLY",
        "property {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Property,
            modifier: Modifier::Readonly,
        },
    ),
    (
        "PROPERTY_DEFAULT_CHANGED",
        "property {symbol} default changed: {detail}",
        Check::PropertyDefaultChanged,
    ),
    (
        "PROPERTY_SCOPE_CHANGED",
        "property {symbol} changed scope: {detail}",
        Check::ScopeChanged(SymbolKind::Property),
    ),
    (
        "PROPERTY_TYPE_CHANGED",
        "property {symbol} type changed: {detail}",
        Check::PropertyTypeChanged,
    ),
    (
        "PROPERTY_VISIBILITY_REDUCED",
        "property {symbol} visibility reduced: {detail}",
        Check::VisibilityReduced(SymbolKind::Property),
    ),
    (
        "METHOD_BECAME_FINAL",
        "method {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Method,
            modifier: Modifier::Final,
        },
    ),
    (
        "METHOD_BECAME_ABSTRACT",
        "method {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Method,
            modifier: Modifier::Abstract,
        },
    ),
    (
        "METHOD_SCOPE_CHANGED",
        "method {symbol} changed scope: {detail}",
        Check::ScopeChanged(SymbolKind::Method),
    ),
    (
        "METHOD_VISIBILITY_REDUCED",
        "method {symbol} visibility reduced: {detail}",
        Check::VisibilityReduced(SymbolKind::Method),
    ),
    (
        "PARAMETER_REMOVED",
        "parameter of {symbol} removed: {detail}",
        Check::ParameterRemoved,
    ),
    (
        "PARAMETER_ADDED_REQUIRED",
        "required parameter added to {symbol}: {detail}",
        Check::ParameterAddedRequired,
    ),
    (
        "PARAMETER_BECAME_REQUIRED",
        "parameter of {symbol} became required: {detail}",
        Check::ParameterBecameRequired,
    ),
    (
        "PARAMETER_CHANGED_KIND",
        "parameter of {symbol} changed kind: {detail}",
        Check::ParameterKindChanged,
    ),
    (
        "INTERFACE_METHOD_ADDED",
        "method {symbol} was added to an interface",
        Check::InterfaceMethodAdded,
    ),
    (
        "FUNCTION_BECAME_INTERNAL",
        "{symbol} became {detail}",
        Check::BecameInternal(Group::Function),
    ),
    (
        "PARAMETER_CHANGED_BY_REFERENCE",
        "parameter of {symbol} changed by-reference: {detail}",
        Check::ParameterByReferenceChanged,
    ),
    (
        "PARAMETER_CHANGED_TYPE",
        "parameter of {symbol} changed type: {detail}",
        Check::ParameterTypeChanged,
    ),
    (
        "RETURN_BY_REFERENCE_CHANGED",
        "return of {symbol} changed by-reference: {detail}",
        Check::ReturnByReferenceChanged,
    ),
    (
        "RETURN_CHANGED_TYPE",
        "return type of {symbol} changed: {detail}",
        Check::ReturnTypeChanged,
    ),
];

/// The symbol groups that `BecameInternal` applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    ClassLike,
    Property,
    Function,
}

/// What a rule compares. Each variant is one detector family, instantiated once per kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Check {
    /// An ancestor of a class-like symbol, direct or inherited, is gone from the new snapshot.
    AncestorRemoved,
    /// A symbol of kind `from` is now kind `to`; the detail is the new kind word.
    KindChanged { from: SymbolKind, to: SymbolKind },
    /// A symbol of `kind` gains `modifier`.
    ModifierAdded {
        kind: SymbolKind,
        modifier: Modifier,
    },
    /// A symbol of the group gains `@internal`.
    BecameInternal(Group),
    /// The value text of a non-private constant differs.
    ConstantValueChanged,
    /// Visibility of a symbol of `kind` is reduced (public > protected > private).
    VisibilityReduced(SymbolKind),
    /// The default value of a property differs; no value and `null` are the same.
    PropertyDefaultChanged,
    /// A symbol of `kind` switches between static and instance.
    ScopeChanged(SymbolKind),
    /// The native type of a property differs.
    PropertyTypeChanged,
    /// A parameter moves between by-value and by-reference, matched by position.
    ParameterByReferenceChanged,
    /// The old callable had parameters the new one no longer declares; the detail names them.
    ParameterRemoved,
    /// The new callable declares a required parameter past the old parameter list.
    ParameterAddedRequired,
    /// A parameter that was optional in the old callable is required in the new one.
    ParameterBecameRequired,
    /// A method appears in an interface that did not declare it before.
    InterfaceMethodAdded,
    /// A parameter of the same name switches between variadic and fixed.
    ParameterKindChanged,
    /// A parameter type changes, other than adding `|null`.
    ParameterTypeChanged,
    /// A callable starts or stops returning by reference.
    ReturnByReferenceChanged,
    /// A declared return type is dropped, or widened (adding `|null` narrows nothing).
    ReturnTypeChanged,
}

/// One symbol of one snapshot, read into the facts the rules compare.
#[derive(Debug, Clone, Default)]
struct Sym {
    kind: Option<SymbolKind>,
    visibility: Option<Visibility>,
    /// Qualified name of the containing symbol, as the snapshot writes it.
    parent: Option<String>,
    internal: bool,
    modifiers: HashSet<Modifier>,
    /// Native type text, `None` when the symbol has no type.
    ty: Option<String>,
    /// Value text, `None` when the symbol has none.
    value: Option<String>,
    /// Identity of each supertype: the resolved target, else the written text.
    supertypes: Vec<String>,
    signature: Option<Signature>,
    file: Option<String>,
    line: Option<i64>,
}

#[derive(Debug, Clone)]
struct Signature {
    returns: Option<String>,
    returns_by_ref: bool,
    /// Parameters in position order.
    params: Vec<Param>,
}

#[derive(Debug, Clone)]
struct Param {
    name: String,
    by_ref: bool,
    /// Has a default value, or is variadic; a caller may omit it.
    optional: bool,
    variadic: bool,
    ty: Option<String>,
}

/// One snapshot keyed by qualified name.
struct Side {
    symbols: BTreeMap<String, Sym>,
}

impl Side {
    fn load(conn: &Connection, snapshot: i64) -> Result<Self> {
        let mut symbols = BTreeMap::new();
        for row in symbols_of(conn, snapshot)? {
            let ty = match row.type_id {
                Some(id) => Some(type_row(conn, id)?.text),
                None => None,
            };
            let modifiers = modifiers_of(conn, row.id)?
                .into_iter()
                .filter_map(|m| m.modifier)
                .collect();
            let mut supertypes = Vec::new();
            for relation in relations_of(conn, row.id)? {
                let target = type_row(conn, relation.type_id)?;
                supertypes.push(target.target_name.unwrap_or(target.text));
            }
            let signature = match signature_of(conn, row.id)? {
                None => None,
                Some(sig) => {
                    let returns = match sig.returns_type_id {
                        Some(id) => Some(type_row(conn, id)?.text),
                        None => None,
                    };
                    let returns_by_ref = attributes_of(conn, row.id)?
                        .iter()
                        .any(|a| a.key == "ext.returns_by_ref" && a.value == "true");
                    let mut params = Vec::new();
                    for p in params_of(conn, row.id)? {
                        let ty = match p.type_id {
                            Some(id) => Some(type_row(conn, id)?.text),
                            None => None,
                        };
                        params.push(Param {
                            name: p.name,
                            by_ref: p.source_kind == "by_ref",
                            optional: p.optional,
                            variadic: p.source_kind == "variadic",
                            ty,
                        });
                    }
                    Some(Signature {
                        returns,
                        returns_by_ref,
                        params,
                    })
                }
            };
            symbols.insert(
                row.qualified_name.clone(),
                Sym {
                    kind: row.kind,
                    visibility: row.visibility,
                    parent: row.parent_name,
                    internal: row.internal,
                    modifiers,
                    ty,
                    value: row.value,
                    supertypes,
                    signature,
                    file: row.file,
                    line: row.line,
                },
            );
        }
        Ok(Side { symbols })
    }

    fn get(&self, qualified: &str) -> Option<&Sym> {
        self.symbols.get(qualified)
    }

    /// Every ancestor of a symbol, through any depth (the transitive closure of its supertypes).
    fn ancestors(&self, qualified: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut stack = vec![qualified.to_string()];
        while let Some(current) = stack.pop() {
            let Some(sym) = self.get(&current) else {
                continue;
            };
            for supertype in &sym.supertypes {
                if out.insert(supertype.clone()) {
                    stack.push(supertype.clone());
                }
            }
        }
        out
    }
}

/// One thing a check found: the symbol it is about and the detail the message shows.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    symbol: String,
    detail: String,
}

fn hit(symbol: &str, detail: impl Into<String>) -> Hit {
    Hit {
        symbol: symbol.to_string(),
        detail: detail.into(),
    }
}

fn detect(check: Check, old: &Side, new: &Side) -> Vec<Hit> {
    if check == Check::InterfaceMethodAdded {
        // Added symbols have no old counterpart, so this check walks the new side.
        return new
            .symbols
            .iter()
            .filter(|(q, n)| {
                !old.symbols.contains_key(*q)
                    && n.kind == Some(SymbolKind::Method)
                    && n.parent
                        .as_deref()
                        .and_then(|p| new.get(p))
                        .is_some_and(|owner| owner.kind == Some(SymbolKind::Interface))
            })
            .map(|(q, _)| hit(q, "added"))
            .collect();
    }
    let mut hits = Vec::new();
    for (qualified, o) in &old.symbols {
        if let Some(n) = new.get(qualified) {
            hits.extend(judge(check, qualified, old, new, o, n));
        }
    }
    hits
}

fn is_callable(sym: &Sym) -> bool {
    matches!(
        sym.kind,
        Some(SymbolKind::Method | SymbolKind::Function | SymbolKind::Constructor)
    )
}

/// Callables that are reachable outside their class: a private one is never checked.
fn not_private(sym: &Sym) -> bool {
    sym.visibility != Some(Visibility::Private)
}

/// The attribute of a symbol that has no signature: its native type and value. A symbol with
/// neither has no attribute row, so no check compares it.
fn attr(sym: &Sym) -> Option<(String, String)> {
    if sym.signature.is_some() || (sym.ty.is_none() && sym.value.is_none()) {
        return None;
    }
    Some((
        sym.ty.clone().unwrap_or_default(),
        sym.value.clone().unwrap_or_default(),
    ))
}

/// Rank of a visibility for reduction checks. Only the three PHP levels have one.
fn rank(visibility: Option<Visibility>) -> Option<u8> {
    match visibility {
        Some(Visibility::Public) => Some(2),
        Some(Visibility::Protected) => Some(1),
        Some(Visibility::Private) => Some(0),
        _ => None,
    }
}

fn type_label(text: &str) -> &str {
    if text.is_empty() { "no type" } else { text }
}

/// True when the class that contains `sym` is final in the old snapshot. A protected member of a
/// final class is not reachable from outside, so its reduction to private is not breaking.
fn owner_is_final(old: &Side, sym: &Sym) -> bool {
    sym.parent
        .as_deref()
        .and_then(|p| old.get(p))
        .is_some_and(|owner| owner.modifiers.contains(&Modifier::Final))
}

fn judge(check: Check, qualified: &str, old: &Side, new: &Side, o: &Sym, n: &Sym) -> Vec<Hit> {
    match check {
        Check::AncestorRemoved => {
            if !matches!(
                o.kind,
                Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Trait)
            ) {
                return vec![];
            }
            old.ancestors(qualified)
                .difference(&new.ancestors(qualified))
                .map(|gone| hit(qualified, gone.clone()))
                .collect()
        }
        Check::KindChanged { from, to } => {
            if o.kind == Some(from) && n.kind == Some(to) {
                vec![hit(qualified, to.as_str().to_ascii_lowercase())]
            } else {
                vec![]
            }
        }
        Check::ModifierAdded { kind, modifier } => {
            if o.kind == Some(kind)
                && n.kind == Some(kind)
                && !o.modifiers.contains(&modifier)
                && n.modifiers.contains(&modifier)
            {
                vec![hit(qualified, modifier.as_str())]
            } else {
                vec![]
            }
        }
        Check::BecameInternal(group) => {
            let applies = match group {
                Group::ClassLike => matches!(
                    o.kind,
                    Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Trait)
                ),
                Group::Property => {
                    o.kind == Some(SymbolKind::Property) && n.kind == Some(SymbolKind::Property)
                }
                Group::Function => {
                    o.kind == Some(SymbolKind::Function) && n.kind == Some(SymbolKind::Function)
                }
            };
            if applies && !o.internal && n.internal {
                vec![hit(qualified, "@internal")]
            } else {
                vec![]
            }
        }
        Check::ConstantValueChanged => {
            if o.kind != Some(SymbolKind::Constant)
                || n.kind != Some(SymbolKind::Constant)
                || o.visibility == Some(Visibility::Private)
            {
                return vec![];
            }
            match (attr(o), attr(n)) {
                (Some((_, ov)), Some((_, nv))) if ov != nv => {
                    vec![hit(qualified, format!("{ov} -> {nv}"))]
                }
                _ => vec![],
            }
        }
        Check::VisibilityReduced(kind) => {
            if o.kind != Some(kind) || n.kind != Some(kind) {
                return vec![];
            }
            let (Some(ro), Some(rn)) = (rank(o.visibility), rank(n.visibility)) else {
                return vec![];
            };
            if rn >= ro {
                return vec![];
            }
            let new_word = n.visibility.map_or("", |v| v.as_str());
            if ro == 2 {
                vec![hit(qualified, format!("public -> {new_word}"))]
            } else if rn == 0 && !owner_is_final(old, o) {
                vec![hit(qualified, "protected -> private")]
            } else {
                vec![]
            }
        }
        Check::PropertyDefaultChanged => {
            if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
                return vec![];
            }
            match (attr(o), attr(n)) {
                (Some((_, ov)), Some((_, nv))) => {
                    let ov = if ov.is_empty() {
                        "null".to_string()
                    } else {
                        ov
                    };
                    let nv = if nv.is_empty() {
                        "null".to_string()
                    } else {
                        nv
                    };
                    if ov != nv {
                        vec![hit(qualified, format!("{ov} -> {nv}"))]
                    } else {
                        vec![]
                    }
                }
                _ => vec![],
            }
        }
        Check::ScopeChanged(kind) => {
            if o.kind != Some(kind) || n.kind != Some(kind) {
                return vec![];
            }
            let was = o.modifiers.contains(&Modifier::Static);
            let is = n.modifiers.contains(&Modifier::Static);
            match (was, is) {
                (true, false) => vec![hit(qualified, "static -> instance")],
                (false, true) => vec![hit(qualified, "instance -> static")],
                _ => vec![],
            }
        }
        Check::PropertyTypeChanged => {
            if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
                return vec![];
            }
            match (attr(o), attr(n)) {
                (Some((ot, _)), Some((nt, _))) if ot != nt => vec![hit(
                    qualified,
                    format!("{} -> {}", type_label(&ot), type_label(&nt)),
                )],
                _ => vec![],
            }
        }
        Check::ParameterByReferenceChanged => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
                return vec![];
            };
            let mut hits = Vec::new();
            for (op, np) in os.params.iter().zip(&ns.params) {
                if op.by_ref && !np.by_ref {
                    hits.push(hit(
                        qualified,
                        format!("{}: by-reference -> by-value", op.name),
                    ));
                } else if !op.by_ref && np.by_ref {
                    hits.push(hit(
                        qualified,
                        format!("{}: by-value -> by-reference", op.name),
                    ));
                }
            }
            hits
        }
        Check::ParameterRemoved => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
                return vec![];
            };
            os.params
                .iter()
                .skip(ns.params.len())
                .map(|p| hit(qualified, p.name.clone()))
                .collect()
        }
        Check::ParameterAddedRequired => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
                return vec![];
            };
            ns.params
                .iter()
                .enumerate()
                .filter(|(i, p)| *i >= os.params.len() && !p.optional && !p.variadic)
                .map(|(_, p)| hit(qualified, p.name.clone()))
                .collect()
        }
        Check::ParameterBecameRequired => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
                return vec![];
            };
            os.params
                .iter()
                .zip(&ns.params)
                .filter(|(op, np)| op.optional && !op.variadic && !np.optional && !np.variadic)
                .map(|(_, np)| hit(qualified, np.name.clone()))
                .collect()
        }
        Check::InterfaceMethodAdded => vec![],
        Check::ParameterKindChanged => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
                return vec![];
            };
            let word = |variadic: bool| if variadic { "variadic" } else { "positional" };
            os.params
                .iter()
                .filter_map(|op| {
                    let np = ns.params.iter().find(|np| np.name == op.name)?;
                    (op.variadic != np.variadic).then(|| {
                        hit(
                            qualified,
                            format!(
                                "{}: {} -> {}",
                                op.name,
                                word(op.variadic),
                                word(np.variadic)
                            ),
                        )
                    })
                })
                .collect()
        }
        Check::ParameterTypeChanged => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
                return vec![];
            };
            let mut hits = Vec::new();
            for (op, np) in os.params.iter().zip(&ns.params) {
                let nt = np.ty.clone().unwrap_or_default();
                if nt.is_empty() {
                    continue;
                }
                let ot = op.ty.clone().unwrap_or_default();
                if ot != nt && nt != format!("{ot}|null") {
                    hits.push(hit(
                        qualified,
                        format!("{}: {} -> {}", op.name, type_label(&ot), nt),
                    ));
                }
            }
            hits
        }
        Check::ReturnByReferenceChanged => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
                return vec![];
            };
            match (os.returns_by_ref, ns.returns_by_ref) {
                (true, false) => vec![hit(qualified, "by-reference -> by-value")],
                (false, true) => vec![hit(qualified, "by-value -> by-reference")],
                _ => vec![],
            }
        }
        Check::ReturnTypeChanged => {
            if !is_callable(o) || !not_private(o) {
                return vec![];
            }
            let Some(ot) = o.signature.as_ref().and_then(|s| s.returns.clone()) else {
                return vec![];
            };
            match n.signature.as_ref().and_then(|s| s.returns.clone()) {
                None => vec![hit(qualified, format!("{ot} -> no type"))],
                Some(nt) if ot != nt && ot != format!("{nt}|null") => {
                    vec![hit(qualified, format!("{ot} -> {nt}"))]
                }
                Some(_) => vec![],
            }
        }
    }
}

/// One PHP rule: its id, message template and the check it runs.
pub struct PhpRule {
    id: &'static str,
    message: &'static str,
    check: Check,
}

impl Rule for PhpRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        self.message
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Side::load(conn, pair.old)?;
        let new = Side::load(conn, pair.new)?;
        Ok(detect(self.check, &old, &new)
            .into_iter()
            .map(|h| {
                let (file, line) = old
                    .get(&h.symbol)
                    .map_or((None, None), |s| (s.file.clone(), s.line));
                Finding {
                    rule: self.id,
                    severity: self.severity(),
                    message: render(
                        self.message,
                        &[("symbol", &h.symbol), ("detail", &h.detail)],
                    ),
                    symbol: h.symbol,
                    file,
                    line,
                }
            })
            .collect())
    }
}

/// The PHP rules, one per kind in `breaking.txt`.
pub fn rules() -> Vec<Box<dyn Rule>> {
    RULES
        .iter()
        .map(|&(id, message, check)| Box::new(PhpRule { id, message, check }) as Box<dyn Rule>)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::model::{
        Kind, Param as ModelParam, ParamKind, SCHEMA_VERSION, Signature as ModelSignature,
        Snapshot, SourceInfo, Supertype, Symbol, TypeRef, Visibility as Vis,
    };

    /// Each finding of one rule over two snapshots.
    fn run(rule: &str, old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, &snapshot(old)).unwrap();
        let new_id = load(&mut conn, &snapshot(new)).unwrap();
        let rules = rules();
        let found = rules.iter().find(|r| r.id() == rule).unwrap();
        found
            .check(
                &conn,
                SnapshotPair {
                    old: old_id,
                    new: new_id,
                },
            )
            .unwrap()
    }

    fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
        Snapshot {
            schema_version: SCHEMA_VERSION,
            language: "php".into(),
            package: "demo".into(),
            source: SourceInfo {
                tool: "test".into(),
                tool_version: None,
                format_version: None,
            },
            symbols,
            unresolved: vec![],
        }
    }

    fn sym(id: &str, kind: Kind, vis: Vis) -> Symbol {
        let mut s = Symbol::new(id, kind, id);
        s.visibility = vis;
        s
    }

    fn class(id: &str) -> Symbol {
        sym(id, Kind::Class, Vis::Public)
    }

    fn abstract_class(id: &str) -> Symbol {
        let mut s = class(id);
        s.modifiers.push("abstract".into());
        s
    }

    fn extending(mut s: Symbol, parent: &str) -> Symbol {
        s.supertypes.push(Supertype {
            relation: "extends".into(),
            ty: TypeRef::text(parent),
        });
        s
    }

    fn member(owner: &str, name: &str, kind: Kind, vis: Vis) -> Symbol {
        let mut s = sym(&format!("{owner}::{name}"), kind, vis);
        s.parent = Some(owner.to_string());
        s
    }

    fn typed(mut s: Symbol, text: &str) -> Symbol {
        s.ty = Some(TypeRef::text(text));
        s
    }

    fn valued(mut s: Symbol, value: &str) -> Symbol {
        s.value = Some(value.to_string());
        s
    }

    fn modified(mut s: Symbol, words: &[&str]) -> Symbol {
        s.modifiers.extend(words.iter().map(|w| w.to_string()));
        s
    }

    fn param(name: &str, kind: ParamKind, ty: Option<&str>) -> ModelParam {
        ModelParam {
            name: name.into(),
            kind,
            ty: ty.map(TypeRef::text),
            optional: false,
            default: None,
        }
    }

    fn callable(
        owner: &str,
        name: &str,
        vis: Vis,
        params: Vec<ModelParam>,
        returns: Option<&str>,
    ) -> Symbol {
        let mut s = member(owner, name, Kind::Method, vis);
        s.signature = Some(ModelSignature {
            params,
            returns: returns.map(TypeRef::text),
            throws: vec![],
        });
        s
    }

    fn by_ref_returning(mut s: Symbol) -> Symbol {
        s.ext
            .insert("returns_by_ref".into(), serde_json::json!(true));
        s
    }

    /// The findings of the named rule as `(symbol, message)` pairs.
    fn messages(rule: &str, old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<(String, String)> {
        run(rule, old, new)
            .into_iter()
            .map(|f| (f.symbol, f.message))
            .collect()
    }

    /// One positive scenario per rule: the old and new snapshots and the one finding expected.
    fn scenarios() -> Vec<(
        &'static str,
        Vec<Symbol>,
        Vec<Symbol>,
        &'static str,
        &'static str,
    )> {
        vec![
            (
                "ANCESTOR_REMOVED",
                vec![class("A"), extending(class("B"), "A")],
                vec![class("A"), class("B")],
                "B",
                "B no longer has the ancestor A",
            ),
            (
                "CLASS_BECAME_ABSTRACT",
                vec![class("A")],
                vec![abstract_class("A")],
                "A",
                "class A became abstract",
            ),
            (
                "CLASS_BECAME_FINAL",
                vec![class("A")],
                vec![modified(class("A"), &["final"])],
                "A",
                "class A became final",
            ),
            (
                "CLASS_BECAME_INTERFACE",
                vec![class("A")],
                vec![sym("A", Kind::Interface, Vis::Public)],
                "A",
                "class A became an interface",
            ),
            (
                "CLASS_BECAME_TRAIT",
                vec![class("A")],
                vec![sym("A", Kind::Trait, Vis::Public)],
                "A",
                "class A became a trait",
            ),
            (
                "CLASS_BECAME_INTERNAL",
                vec![class("A")],
                vec![{
                    let mut s = class("A");
                    s.internal = true;
                    s
                }],
                "A",
                "A became @internal",
            ),
            (
                "INTERFACE_BECAME_CLASS",
                vec![sym("A", Kind::Interface, Vis::Public)],
                vec![class("A")],
                "A",
                "interface A became a class",
            ),
            (
                "INTERFACE_BECAME_TRAIT",
                vec![sym("A", Kind::Interface, Vis::Public)],
                vec![sym("A", Kind::Trait, Vis::Public)],
                "A",
                "interface A became a trait",
            ),
            (
                "TRAIT_BECAME_CLASS",
                vec![sym("A", Kind::Trait, Vis::Public)],
                vec![class("A")],
                "A",
                "trait A became a class",
            ),
            (
                "TRAIT_BECAME_INTERFACE",
                vec![sym("A", Kind::Trait, Vis::Public)],
                vec![sym("A", Kind::Interface, Vis::Public)],
                "A",
                "trait A became an interface",
            ),
            (
                "CONSTANT_VALUE_CHANGED",
                vec![valued(member("A", "X", Kind::Constant, Vis::Public), "1")],
                vec![valued(member("A", "X", Kind::Constant, Vis::Public), "'1'")],
                "A::X",
                "constant A::X changed value: 1 -> '1'",
            ),
            (
                "CONSTANT_BECAME_FINAL",
                vec![member("A", "X", Kind::Constant, Vis::Public)],
                vec![modified(
                    member("A", "X", Kind::Constant, Vis::Public),
                    &["final"],
                )],
                "A::X",
                "constant A::X became final",
            ),
            (
                "CONSTANT_VISIBILITY_REDUCED",
                vec![member("A", "X", Kind::Constant, Vis::Public)],
                vec![member("A", "X", Kind::Constant, Vis::Protected)],
                "A::X",
                "constant A::X visibility reduced: public -> protected",
            ),
            (
                "PROPERTY_BECAME_INTERNAL",
                vec![member("A", "p", Kind::Property, Vis::Public)],
                vec![{
                    let mut s = member("A", "p", Kind::Property, Vis::Public);
                    s.internal = true;
                    s
                }],
                "A::p",
                "A::p became @internal",
            ),
            (
                "PROPERTY_BECAME_READONLY",
                vec![typed(member("A", "p", Kind::Property, Vis::Public), "int")],
                vec![modified(
                    typed(member("A", "p", Kind::Property, Vis::Public), "int"),
                    &["readonly"],
                )],
                "A::p",
                "property A::p became readonly",
            ),
            (
                "PROPERTY_DEFAULT_CHANGED",
                vec![valued(member("A", "p", Kind::Property, Vis::Public), "1")],
                vec![valued(member("A", "p", Kind::Property, Vis::Public), "2")],
                "A::p",
                "property A::p default changed: 1 -> 2",
            ),
            (
                "PROPERTY_SCOPE_CHANGED",
                vec![modified(
                    member("A", "p", Kind::Property, Vis::Public),
                    &["static"],
                )],
                vec![member("A", "p", Kind::Property, Vis::Public)],
                "A::p",
                "property A::p changed scope: static -> instance",
            ),
            (
                "PROPERTY_TYPE_CHANGED",
                vec![typed(member("A", "p", Kind::Property, Vis::Public), "int")],
                vec![typed(
                    member("A", "p", Kind::Property, Vis::Public),
                    "string",
                )],
                "A::p",
                "property A::p type changed: int -> string",
            ),
            (
                "PROPERTY_VISIBILITY_REDUCED",
                vec![member("A", "p", Kind::Property, Vis::Protected)],
                vec![member("A", "p", Kind::Property, Vis::Private)],
                "A::p",
                "property A::p visibility reduced: protected -> private",
            ),
            (
                "METHOD_BECAME_FINAL",
                vec![callable("A", "m", Vis::Public, vec![], None)],
                vec![{
                    let mut s = callable("A", "m", Vis::Public, vec![], None);
                    s.modifiers.push("final".into());
                    s
                }],
                "A::m",
                "method A::m became final",
            ),
            (
                "METHOD_SCOPE_CHANGED",
                vec![callable("A", "m", Vis::Public, vec![], None)],
                vec![{
                    let mut s = callable("A", "m", Vis::Public, vec![], None);
                    s.modifiers.push("static".into());
                    s
                }],
                "A::m",
                "method A::m changed scope: instance -> static",
            ),
            (
                "METHOD_VISIBILITY_REDUCED",
                vec![callable("A", "m", Vis::Public, vec![], None)],
                vec![callable("A", "m", Vis::Private, vec![], None)],
                "A::m",
                "method A::m visibility reduced: public -> private",
            ),
            (
                "PARAMETER_CHANGED_BY_REFERENCE",
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Positional, None)],
                    None,
                )],
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::ByRef, None)],
                    None,
                )],
                "A::m",
                "parameter of A::m changed by-reference: x: by-value -> by-reference",
            ),
            (
                "PARAMETER_CHANGED_KIND",
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Positional, None)],
                    None,
                )],
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Variadic, None)],
                    None,
                )],
                "A::m",
                "parameter of A::m changed kind: x: positional -> variadic",
            ),
            (
                "PARAMETER_CHANGED_TYPE",
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Positional, Some("int"))],
                    None,
                )],
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Positional, Some("string"))],
                    None,
                )],
                "A::m",
                "parameter of A::m changed type: x: int -> string",
            ),
            (
                "RETURN_BY_REFERENCE_CHANGED",
                vec![by_ref_returning(callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![],
                    None,
                ))],
                vec![callable("A", "m", Vis::Public, vec![], None)],
                "A::m",
                "return of A::m changed by-reference: by-reference -> by-value",
            ),
            (
                "RETURN_CHANGED_TYPE",
                vec![callable("A", "m", Vis::Public, vec![], Some("int"))],
                vec![callable("A", "m", Vis::Public, vec![], Some("string"))],
                "A::m",
                "return type of A::m changed: int -> string",
            ),
            (
                "METHOD_BECAME_ABSTRACT",
                vec![callable("A", "m", Vis::Public, vec![], None)],
                vec![{
                    let mut s = callable("A", "m", Vis::Public, vec![], None);
                    s.modifiers.push("abstract".into());
                    s
                }],
                "A::m",
                "method A::m became abstract",
            ),
            (
                "PARAMETER_REMOVED",
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![
                        param("x", ParamKind::Positional, None),
                        param("y", ParamKind::Positional, None),
                    ],
                    None,
                )],
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Positional, None)],
                    None,
                )],
                "A::m",
                "parameter of A::m removed: y",
            ),
            (
                "PARAMETER_ADDED_REQUIRED",
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Positional, None)],
                    None,
                )],
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![
                        param("x", ParamKind::Positional, None),
                        param("y", ParamKind::Positional, None),
                    ],
                    None,
                )],
                "A::m",
                "required parameter added to A::m: y",
            ),
            (
                "PARAMETER_BECAME_REQUIRED",
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![{
                        let mut p = param("x", ParamKind::Positional, None);
                        p.optional = true;
                        p
                    }],
                    None,
                )],
                vec![callable(
                    "A",
                    "m",
                    Vis::Public,
                    vec![param("x", ParamKind::Positional, None)],
                    None,
                )],
                "A::m",
                "parameter of A::m became required: x",
            ),
            (
                "INTERFACE_METHOD_ADDED",
                vec![sym("A", Kind::Interface, Vis::Public)],
                vec![
                    sym("A", Kind::Interface, Vis::Public),
                    member("A", "m", Kind::Method, Vis::Public),
                ],
                "A::m",
                "method A::m was added to an interface",
            ),
            (
                "FUNCTION_BECAME_INTERNAL",
                vec![sym("f", Kind::Function, Vis::Public)],
                vec![{
                    let mut s = sym("f", Kind::Function, Vis::Public);
                    s.internal = true;
                    s
                }],
                "f",
                "f became @internal",
            ),
        ]
    }

    #[test]
    fn the_ids_are_the_kinds_of_breaking_txt_in_order() {
        // breaking.txt lists Roave's kinds; the concept rules below are added on top of them.
        let listed: Vec<&str> = include_str!("../../../languages/php/rules/breaking.txt")
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        let ported: Vec<&str> = rules().iter().map(|r| r.id()).collect();
        let missing: Vec<&&str> = listed.iter().filter(|id| !ported.contains(id)).collect();
        assert!(missing.is_empty(), "not ported: {missing:?}");
        let added: Vec<&str> = ported
            .iter()
            .copied()
            .filter(|id| !listed.contains(id))
            .collect();
        assert_eq!(
            added,
            [
                "METHOD_BECAME_ABSTRACT",
                "PARAMETER_REMOVED",
                "PARAMETER_ADDED_REQUIRED",
                "PARAMETER_BECAME_REQUIRED",
                "PARAMETER_CHANGED_KIND",
                "INTERFACE_METHOD_ADDED",
                "FUNCTION_BECAME_INTERNAL",
            ]
        );
    }

    #[test]
    fn every_rule_reports_its_change_once_with_its_message() {
        for (rule, old, new, symbol, message) in scenarios() {
            let found = messages(rule, old, new);
            assert_eq!(
                found,
                vec![(symbol.to_string(), message.to_string())],
                "{rule}"
            );
        }
    }

    #[test]
    fn every_rule_is_silent_when_nothing_changed() {
        for (rule, old, _, _, _) in scenarios() {
            assert!(run(rule, old.clone(), old).is_empty(), "{rule}");
        }
    }

    #[test]
    fn ancestor_removed_follows_inheritance_through_any_depth() {
        // C extends B, B extends A. Dropping B's extends removes A from C too.
        let old = vec![
            class("A"),
            extending(class("B"), "A"),
            extending(class("C"), "B"),
        ];
        let new = vec![class("A"), class("B"), extending(class("C"), "B")];
        let found = messages("ANCESTOR_REMOVED", old, new);
        assert_eq!(
            found,
            vec![
                (
                    "B".to_string(),
                    "B no longer has the ancestor A".to_string()
                ),
                (
                    "C".to_string(),
                    "C no longer has the ancestor A".to_string()
                ),
            ]
        );
    }

    #[test]
    fn a_constant_value_is_compared_as_written() {
        // '1' and 1 are different values, as in the old rule.
        assert_eq!(
            messages(
                "CONSTANT_VALUE_CHANGED",
                vec![valued(member("A", "X", Kind::Constant, Vis::Public), "1")],
                vec![valued(member("A", "X", Kind::Constant, Vis::Public), "1")],
            ),
            vec![]
        );
    }

    #[test]
    fn a_private_constant_value_is_not_checked() {
        let old = vec![valued(member("A", "X", Kind::Constant, Vis::Private), "1")];
        let new = vec![valued(member("A", "X", Kind::Constant, Vis::Private), "2")];
        assert!(run("CONSTANT_VALUE_CHANGED", old, new).is_empty());
    }

    #[test]
    fn an_untyped_property_with_no_default_equals_a_null_default() {
        let old = vec![member("A", "p", Kind::Property, Vis::Public)];
        let new = vec![valued(
            member("A", "p", Kind::Property, Vis::Public),
            "null",
        )];
        assert!(run("PROPERTY_DEFAULT_CHANGED", old, new).is_empty());
    }

    #[test]
    fn a_protected_member_of_a_final_class_going_private_is_not_breaking() {
        let final_class = modified(class("A"), &["final"]);
        let old = vec![
            final_class.clone(),
            member("A", "p", Kind::Property, Vis::Protected),
        ];
        let new = vec![final_class, member("A", "p", Kind::Property, Vis::Private)];
        assert!(run("PROPERTY_VISIBILITY_REDUCED", old, new).is_empty());
    }

    #[test]
    fn a_parameter_gaining_null_is_a_widening_not_a_change() {
        let old = vec![callable(
            "A",
            "m",
            Vis::Public,
            vec![param("x", ParamKind::Positional, Some("int"))],
            None,
        )];
        let new = vec![callable(
            "A",
            "m",
            Vis::Public,
            vec![param("x", ParamKind::Positional, Some("int|null"))],
            None,
        )];
        assert!(run("PARAMETER_CHANGED_TYPE", old, new).is_empty());
    }

    #[test]
    fn a_return_type_losing_null_is_a_narrowing_not_a_change() {
        let old = vec![callable("A", "m", Vis::Public, vec![], Some("int|null"))];
        let new = vec![callable("A", "m", Vis::Public, vec![], Some("int"))];
        assert!(run("RETURN_CHANGED_TYPE", old, new).is_empty());
    }

    #[test]
    fn dropping_a_return_type_is_breaking() {
        let old = vec![callable("A", "m", Vis::Public, vec![], Some("int"))];
        let new = vec![callable("A", "m", Vis::Public, vec![], None)];
        let found = messages("RETURN_CHANGED_TYPE", old, new);
        assert_eq!(
            found,
            vec![(
                "A::m".to_string(),
                "return type of A::m changed: int -> no type".to_string()
            )]
        );
    }

    #[test]
    fn a_private_method_is_not_checked_for_its_signature() {
        let old = vec![callable(
            "A",
            "m",
            Vis::Private,
            vec![param("x", ParamKind::Positional, Some("int"))],
            None,
        )];
        let new = vec![callable(
            "A",
            "m",
            Vis::Private,
            vec![param("x", ParamKind::Positional, Some("string"))],
            None,
        )];
        assert!(run("PARAMETER_CHANGED_TYPE", old, new).is_empty());
    }
}
