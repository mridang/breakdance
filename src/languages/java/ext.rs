//! The single place that builds `Symbol.ext` JSON. The keys a type or member carries, and the list
//! of things the HTML input cannot give, are built here from typed values, so no other file in this
//! adapter writes JSON.

use super::model::{Member, MemberKind, Modifier, Parameter, Type};
use crate::model::{Kind, Origin, Symbol, TypeRef};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The `ext` entries of one symbol, keyed by name.
pub(crate) type Ext = BTreeMap<String, Value>;

/// The keys a type carries: how javadoc declared it, its modifiers and its non-implicit supertypes.
pub(crate) fn of_type(t: &Type) -> Ext {
    let always = [
        entry("java_kind", json!(t.kind.name().to_lowercase())),
        entry("kind", json!(t.kind.name())),
        entry("nesting", json!(t.nesting.name())),
        entry("modifiers", json!(words(&t.modifiers))),
    ];
    let superclass = t
        .superclass
        .as_ref()
        .map(|superclass| entry("superclass", json!(superclass)));
    let permits = (!t.permits.is_empty()).then(|| entry("permits", json!(t.permits)));
    always
        .into_iter()
        .chain(superclass)
        .chain(permits)
        .collect()
}

/// The keys a method, constructor, field, enum constant or record component carries: its kind and
/// modifiers, its result, whether it is variadic, whether it is a record component, an enum
/// constant's position, and the annotations of its parameters.
pub(crate) fn of_member(m: &Member, ordinal: Option<usize>) -> Ext {
    let base = [
        entry("kind", json!(m.kind.name())),
        entry("modifiers", json!(words(&m.modifiers))),
    ];
    let return_type = m
        .return_type
        .as_ref()
        .map(|return_type| entry("returnType", json!(return_type)));
    let var_args = m.var_args.then(|| entry("varArgs", json!(true)));
    let record_component =
        (m.kind == MemberKind::RecordComponent).then(|| entry("record_component", json!(true)));
    let ordinal = ordinal.map(|ordinal| entry("ordinal", json!(ordinal)));
    base.into_iter()
        .chain(return_type)
        .chain(var_args)
        .chain(record_component)
        .chain(ordinal)
        .chain(param_annotations(&m.parameters))
        .collect()
}

/// The annotations of the parameters that have any, keyed by parameter name.
fn param_annotations(parameters: &[Parameter]) -> Option<(String, Value)> {
    let annotated: Map<String, Value> = parameters
        .iter()
        .filter(|p| !p.annotations.is_empty())
        .map(|p| (p.name.clone(), json!(p.annotations)))
        .collect();
    (!annotated.is_empty()).then(|| entry("param_annotations", Value::Object(annotated)))
}

/// Adds the `html_omits` entry to a symbol: what the HTML input cannot give for it.
pub(crate) fn with_html_omits(s: Symbol, has_constants: bool) -> Symbol {
    let omits = html_omits(&s, has_constants);
    Symbol {
        ext: s.ext.into_iter().chain(omits).collect(),
        ..s
    }
}

/// The `html_omits` entry for a symbol, listing by name what this input cannot give. Javadoc does
/// not render `@hidden` or `@internal`, nor parameter annotations, and it leaves out annotations
/// that are not documented. A static final field is listed as `constant_values` when the input has
/// no constants page, and a type printed by its simple name is listed as `unlinked_type`.
fn html_omits(s: &Symbol, has_constants: bool) -> Ext {
    let callable = matches!(s.kind, Kind::Method | Kind::Constructor);
    let has_params = s.signature.as_ref().is_some_and(|g| !g.params.is_empty());
    let constant = s.kind == Kind::Field
        && !has_constants
        && s.modifiers.iter().any(|m| m == "static")
        && s.modifiers.iter().any(|m| m == "final");
    let names: Vec<&str> = ["internal_tags", "undocumented_annotations"]
        .into_iter()
        .chain(callable.then_some("synchronized_native"))
        .chain((callable && has_params).then_some("param_annotations"))
        .chain((s.kind == Kind::Enum).then_some("enum_sealed"))
        .chain(constant.then_some("constant_values"))
        .chain(refers_to_unknown(s).then_some("unlinked_type"))
        .collect();
    std::iter::once(entry("html_omits", json!(names))).collect()
}

/// Whether a type the symbol names is printed by its simple name, so its package is unknown.
fn refers_to_unknown(s: &Symbol) -> bool {
    /// Whether the type, or one of its arguments, has an unknown origin.
    fn unknown(t: &TypeRef) -> bool {
        t.origin == Origin::Unknown || t.args.iter().any(unknown)
    }
    s.ty.iter()
        .chain(s.signature.iter().flat_map(|g| {
            g.params
                .iter()
                .filter_map(|p| p.ty.as_ref())
                .chain(g.returns.iter())
                .chain(g.throws.iter())
        }))
        .chain(s.supertypes.iter().map(|st| &st.ty))
        .any(unknown)
}

/// One `ext` entry, with its key as a string.
fn entry(key: &str, value: Value) -> (String, Value) {
    (key.to_string(), value)
}

/// The modifier words, in the order they are held.
fn words(modifiers: &[Modifier]) -> Vec<&str> {
    modifiers.iter().map(Modifier::word).collect()
}

#[cfg(test)]
#[path = "ext.test.rs"]
mod tests;
