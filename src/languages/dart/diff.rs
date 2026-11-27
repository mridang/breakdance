//! Dart type relations for the diff engine.
//!
//! Decides whether one written type is a subtype of another, from Dart core types and from the
//! class hierarchy in the snapshots being compared. `None` means the relation cannot be decided
//! from the snapshot (type parameters, function types, `dynamic` on the sub side, unknown names),
//! and the caller keeps its review-level finding in that case.

use crate::model::{Kind, Symbol};
use std::collections::BTreeMap;

/// How the new type relates to the old one, read as "what callers see".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// The new type is a subtype of the old one: the type got narrower.
    Narrower,
    /// The old type is a subtype of the new one: the type got wider.
    Wider,
    /// Neither is a subtype of the other.
    Unrelated,
}

/// Top-level class-like declarations of both snapshots, keyed by simple name.
/// A name declared twice with different ids is ambiguous and resolves to nothing.
pub struct Hierarchy<'a> {
    classes: BTreeMap<&'a str, Option<&'a Symbol>>,
}

impl<'a> Hierarchy<'a> {
    pub fn new(snapshots: &[&'a [Symbol]]) -> Self {
        let mut classes: BTreeMap<&str, Option<&Symbol>> = BTreeMap::new();
        for symbols in snapshots {
            for s in symbols.iter() {
                if s.parent.is_some()
                    || !matches!(
                        s.kind,
                        Kind::Class | Kind::Interface | Kind::Mixin | Kind::Enum
                    )
                {
                    continue;
                }
                classes
                    .entry(s.name.as_str())
                    .and_modify(|e| {
                        if e.is_some_and(|prev| prev.id != s.id) {
                            *e = None;
                        }
                    })
                    .or_insert(Some(s));
            }
        }
        Hierarchy { classes }
    }

    fn lookup(&self, name: &str) -> Option<Option<&'a Symbol>> {
        self.classes.get(name).copied()
    }
}

/// Dart core types whose direct supertypes are known in full (besides `Object`). `$0` stands for
/// the first type argument of the subtype.
fn core_supers(base: &str) -> Option<&'static [&'static str]> {
    Some(match base {
        "int" | "double" => &["num"],
        "num" | "String" | "bool" | "Null" | "Iterable" | "Future" | "Stream" | "Map" => &[],
        "List" | "Set" => &["Iterable<$0>"],
        _ => return None,
    })
}

/// Replaces whole identifiers named in `names` with the matching entry of `args`.
fn subst(text: &str, names: &[&str], args: &[String]) -> String {
    if names.is_empty() || names.len() != args.len() {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        match names.iter().position(|n| *n == word.as_str()) {
            Some(i) => out.push_str(&args[i]),
            None => out.push_str(word),
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// A written type split into its base name, top-level type arguments and nullability.
struct Parsed {
    base: String,
    args: Vec<String>,
    nullable: bool,
}

fn parse(text: &str) -> Option<Parsed> {
    let mut t = text.trim();
    if t.starts_with('(') || t.contains("->") || t.contains("Function") {
        return None;
    }
    let nullable = match t.strip_suffix('?') {
        Some(rest) => {
            t = rest.trim_end();
            true
        }
        None => false,
    };
    let (base, args) = match t.find('<') {
        Some(i) if t.ends_with('>') => (&t[..i], split_args(&t[i + 1..t.len() - 1])),
        Some(_) => return None,
        None => (t, vec![]),
    };
    if base.is_empty() || base.contains(char::is_whitespace) {
        return None;
    }
    Some(Parsed {
        base: base.to_owned(),
        args,
        nullable,
    })
}

/// Splits `A, Map<K, V>, B` at commas outside angle brackets and parentheses.
fn split_args(inner: &str) -> Vec<String> {
    let (mut depth, mut start, mut out) = (0i32, 0usize, Vec::new());
    for (i, c) in inner.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(inner[start..i].trim().to_owned());
                start = i + 1;
            }
            _ => {}
        }
    }
    let last = inner[start..].trim();
    if !last.is_empty() {
        out.push(last.to_owned());
    }
    out
}

const MAX_DEPTH: u32 = 16;

/// `Some(true)` when `sub` is a subtype of `sup`, `Some(false)` when it certainly is not,
/// `None` when the snapshot does not settle it.
pub fn is_subtype(sub: &str, sup: &str, h: &Hierarchy) -> Option<bool> {
    sub_rel(sub.trim(), sup.trim(), h, 0)
}

fn sub_rel(a: &str, b: &str, h: &Hierarchy, depth: u32) -> Option<bool> {
    if depth > MAX_DEPTH {
        return None;
    }
    if a == b {
        return Some(true);
    }
    let (pa, pb) = (parse(a)?, parse(b)?);
    if pb.base == "dynamic" || pb.base == "void" {
        return Some(true);
    }
    if pa.base == "dynamic" {
        // `dynamic` is both top and bottom for assignment; the snapshot cannot order it.
        return None;
    }
    if pa.base == "Never" {
        return Some(true);
    }
    if pa.nullable && !pb.nullable {
        return Some(false);
    }
    if pb.base == "Object" {
        return Some(true);
    }
    if pa.base == "Null" {
        return Some(pb.nullable || pb.base == "Null");
    }
    if pa.base == pb.base {
        if pa.args.is_empty() && pb.args.is_empty() {
            return Some(true);
        }
        if pa.args.len() != pb.args.len() {
            return None;
        }
        let mut all = true;
        for (x, y) in pa.args.iter().zip(&pb.args) {
            if !sub_rel(x, y, h, depth + 1)? {
                all = false;
            }
        }
        return Some(all);
    }
    let supers = supertypes_of(&pa, h)?;
    let mut decided = true;
    for s in supers {
        match sub_rel(&s, b, h, depth + 1) {
            Some(true) => return Some(true),
            Some(false) => {}
            None => decided = false,
        }
    }
    decided.then_some(false)
}

/// Direct supertypes of a base type as written, or `None` when the type is not known.
fn supertypes_of(p: &Parsed, h: &Hierarchy) -> Option<Vec<String>> {
    if let Some(core) = core_supers(&p.base) {
        let first = p.args.first().map_or("dynamic", String::as_str);
        return Some(core.iter().map(|s| s.replace("$0", first)).collect());
    }
    let sym = h.lookup(&p.base)??;
    let names: Vec<&str> = sym.type_params.iter().map(|t| t.name.as_str()).collect();
    Some(
        sym.supertypes
            .iter()
            .map(|s| subst(&s.ty.text, &names, &p.args))
            .collect(),
    )
}

/// Direction of a change from `old` to `new`, or `None` when it cannot be decided.
pub fn direction(old: &str, new: &str, h: &Hierarchy) -> Option<Direction> {
    let narrower = is_subtype(new, old, h);
    let wider = is_subtype(old, new, h);
    match (narrower, wider) {
        (Some(true), Some(true)) => None,
        (Some(true), _) => Some(Direction::Narrower),
        (_, Some(true)) => Some(Direction::Wider),
        (Some(false), Some(false)) => Some(Direction::Unrelated),
        _ => None,
    }
}

/// Dart records are structural: any change to a record type's fields changes the type.
pub fn is_record(text: &str) -> bool {
    text.trim().starts_with('(')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Supertype, TypeRef};

    fn class(name: &str, supers: &[&str]) -> Symbol {
        let mut s = Symbol::new(format!("pkg#{name}"), Kind::Class, name);
        s.supertypes = supers
            .iter()
            .map(|t| Supertype {
                relation: "extends".into(),
                ty: TypeRef::text(*t),
            })
            .collect();
        s
    }

    fn h(symbols: &[Symbol]) -> Hierarchy<'_> {
        Hierarchy::new(&[symbols])
    }

    #[test]
    fn nullable_is_wider_than_non_null() {
        let none: [Symbol; 0] = [];
        let hi = h(&none);
        assert_eq!(direction("String", "String?", &hi), Some(Direction::Wider));
        assert_eq!(
            direction("String?", "String", &hi),
            Some(Direction::Narrower)
        );
    }

    #[test]
    fn core_numeric_and_top_types() {
        let none: [Symbol; 0] = [];
        let hi = h(&none);
        assert_eq!(direction("int", "num", &hi), Some(Direction::Wider));
        assert_eq!(direction("num", "int", &hi), Some(Direction::Narrower));
        assert_eq!(direction("int", "String", &hi), Some(Direction::Unrelated));
        assert_eq!(direction("int", "Object?", &hi), Some(Direction::Wider));
        assert_eq!(direction("Object?", "dynamic", &hi), Some(Direction::Wider));
        assert_eq!(
            direction("dynamic", "Object?", &hi),
            Some(Direction::Narrower)
        );
    }

    #[test]
    fn generics_are_covariant_in_their_arguments() {
        let none: [Symbol; 0] = [];
        let hi = h(&none);
        assert_eq!(
            direction("List<int>", "Iterable<num>", &hi),
            Some(Direction::Wider)
        );
        assert_eq!(
            direction("List<int>", "List<num>", &hi),
            Some(Direction::Wider)
        );
        assert_eq!(
            direction("Map<String, String>", "Map<String, String?>", &hi),
            Some(Direction::Wider)
        );
        assert_eq!(
            direction("Map<String, dynamic>", "Map<String, String>", &hi),
            Some(Direction::Narrower)
        );
        assert_eq!(
            direction("Map<String, String>", "Map<String, dynamic>", &hi),
            Some(Direction::Wider)
        );
    }

    #[test]
    fn user_classes_follow_the_snapshot_hierarchy() {
        let symbols = vec![
            class("SomeSubType", &["SomeSuperType"]),
            class("SomeSuperType", &[]),
        ];
        let hi = h(&symbols);
        assert_eq!(
            direction("SomeSubType", "SomeSuperType", &hi),
            Some(Direction::Wider)
        );
        assert_eq!(
            direction("SomeSuperType", "SomeSubType", &hi),
            Some(Direction::Narrower)
        );
        assert_eq!(
            direction("SomeSuperType", "int", &hi),
            Some(Direction::Unrelated)
        );
    }

    #[test]
    fn generic_user_classes_substitute_their_type_arguments() {
        let mut box_ = class("Box", &["Iterable<T>"]);
        box_.type_params = vec![crate::model::TypeParam {
            name: "T".into(),
            bounds: vec![],
            variance: None,
            default: None,
        }];
        let symbols = vec![box_];
        let hi = h(&symbols);
        assert_eq!(
            direction("Box<int>", "Iterable<num>", &hi),
            Some(Direction::Wider)
        );
        assert_eq!(
            direction("Box<int>", "Iterable<String>", &hi),
            Some(Direction::Unrelated)
        );
    }

    #[test]
    fn unknown_names_and_type_parameters_stay_undecided() {
        let none: [Symbol; 0] = [];
        let hi = h(&none);
        assert_eq!(direction("Unknown", "int", &hi), None);
        assert_eq!(direction("T", "int", &hi), None);
        assert_eq!(direction("int Function(int)", "int", &hi), None);
    }

    #[test]
    fn ambiguous_class_names_are_not_resolved() {
        let mut other = class("Thing", &["Base"]);
        other.id = "pkg2#Thing".into();
        let symbols = vec![class("Thing", &[]), other];
        let hi = h(&symbols);
        assert_eq!(direction("Thing", "Base", &hi), None);
    }

    #[test]
    fn record_types_are_recognised() {
        assert!(is_record("({int? a, String b})"));
        assert!(!is_record("Map<String, int>"));
    }
}
