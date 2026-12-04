//! Adds the attributes, documentation, visibility and extension fields that a type symbol carries.

use super::facts::TypeFacts;
use crate::languages::dotnet::attrs::deprecation::{deprecation, hidden_from_editor};
use crate::languages::dotnet::attrs::nullable::{annotation, is_compiler_noise};
use crate::languages::dotnet::clr::generics::enum_underlying;
use crate::languages::dotnet::ext;
use crate::languages::dotnet::raw::node::Node;
use crate::model::*;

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
    if let Some(ns) = t.namespace.as_deref() {
        ext::set(&mut s.ext, "namespace", ns);
    }
    if facts.raw_vis != "public" {
        ext::set(&mut s.ext, "accessibility", facts.raw_vis.clone());
    }
    if facts.vis_defaulted {
        ext::set(&mut s.ext, "default_visibility", true);
    }
    ext::set(&mut s.ext, "kind", t.kind.clone());
    ext::set(&mut s.ext, "visibility", facts.raw_vis.clone());
    if facts.is_record {
        ext::set(&mut s.ext, "record", true);
    }
    if let Some(b) = t
        .inheritance
        .iter()
        .map(String::as_str)
        .rfind(|b| *b != "System.Object")
    {
        ext::set(&mut s.ext, "baseType", b);
    }
    let ifaces: Vec<&str> = t.implements.iter().map(String::as_str).collect();
    if !ifaces.is_empty() {
        ext::set(&mut s.ext, "interfaces", ifaces);
    }
    if facts.kind == Kind::Enum {
        ext::set(&mut s.ext, "underlying_type", enum_underlying(facts.rest));
        if t.attributes.iter().any(|a| a.ty == "System.FlagsAttribute") {
            ext::set(&mut s.ext, "flags", true);
        }
    }
    if t.kind == "delegate" {
        ext::set(&mut s.ext, "delegate", true);
    }
}
