//! Adds the attributes, documentation, visibility and extension fields that a type symbol carries.

use super::facts::TypeFacts;
use crate::dotnet::attrs::deprecation::{deprecation, hidden_from_editor};
use crate::dotnet::attrs::nullable::{annotation, is_compiler_noise};
use crate::dotnet::clr::generics::enum_underlying;
use crate::dotnet::raw::node::Node;
use crate::dotnet::text::csharp::uid_of;
use crate::model::*;
use serde_json::json;

/// Fills the deprecation, annotation, documentation and extension fields of a type symbol.
pub(crate) fn annotate_type(s: &mut Symbol, t: &Node, facts: &TypeFacts<'_>) {
    s.deprecated = deprecation(&t.attributes);
    s.internal = hidden_from_editor(&t.attributes);
    s.docs = t.summary.clone().filter(|d| !d.is_empty());
    s.annotations = t
        .attributes
        .iter()
        .filter(|a| !is_compiler_noise(a))
        .map(annotation)
        .collect();
    if let Some(ns) = uid_of(&t.namespace) {
        s.ext.insert("namespace".into(), json!(ns));
    }
    if facts.raw_vis != "public" {
        s.ext.insert("accessibility".into(), json!(facts.raw_vis));
    }
    if facts.vis_defaulted {
        s.ext.insert("default_visibility".into(), json!(true));
    }
    s.ext.insert("kind".into(), json!(t.kind));
    s.ext.insert("visibility".into(), json!(facts.raw_vis));
    if facts.is_record {
        s.ext.insert("record".into(), json!(true));
    }
    if let Some(b) = t
        .inheritance
        .iter()
        .filter_map(uid_of)
        .rfind(|b| *b != "System.Object")
    {
        s.ext.insert("baseType".into(), json!(b));
    }
    let ifaces: Vec<&str> = t.implements.iter().filter_map(uid_of).collect();
    if !ifaces.is_empty() {
        s.ext.insert("interfaces".into(), json!(ifaces));
    }
    if facts.kind == Kind::Enum {
        s.ext
            .insert("underlying_type".into(), json!(enum_underlying(facts.rest)));
        if t.attributes.iter().any(|a| a.ty == "System.FlagsAttribute") {
            s.ext.insert("flags".into(), json!(true));
        }
    }
    if t.kind == "delegate" {
        s.ext.insert("delegate".into(), json!(true));
    }
}
