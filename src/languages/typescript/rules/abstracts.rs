//! Abstract rules: a class or a method gains `abstract`, so `new` or an inherited implementation
//! changes.

use super::group::Group;
use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::{callable_pairs, grouped};
use super::side::Side;
use crate::ir::vocab::SymbolKind;

/// The classes that gain `abstract` on the new side.
fn class_became_abstract(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            *go == Group::Class && *gn == Group::Class && n.is_abstract && !o.is_abstract
        })
        .map(|(_, n, _, _)| hit(n, ""))
        .collect()
}

/// The methods that gain `abstract` on the new side.
fn method_became_abstract(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| n.row.kind == Some(SymbolKind::Method) && n.is_abstract && !o.is_abstract)
        .map(|(_, n)| hit(n, ""))
        .collect()
}

ts_rule!(
    /// CLASS_BECAME_ABSTRACT: a class gains `abstract`.
    ///
    /// Example: old `export class Client {}`, new `export abstract class Client {}`.
    /// Why: `new Client()` stops compiling.
    /// Exceptions: a class that was already abstract.
    ClassBecameAbstract,
    "CLASS_BECAME_ABSTRACT",
    "{symbol} became abstract",
    class_became_abstract
);

ts_rule!(
    /// METHOD_BECAME_ABSTRACT: a method gains `abstract`.
    ///
    /// Example: old `run(): void { }`, new `abstract run(): void;`.
    /// Why: subclasses that do not implement the method stop compiling.
    /// Exceptions: a method that was already abstract, and functions that are not methods.
    MethodBecameAbstract,
    "METHOD_BECAME_ABSTRACT",
    "{symbol} became abstract",
    method_became_abstract
);
