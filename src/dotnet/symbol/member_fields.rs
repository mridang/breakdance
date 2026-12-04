//! Adds the attributes, documentation, visibility and extension fields that a member symbol
//! carries.

use crate::dotnet::attrs::deprecation::{deprecation, hidden_from_editor};
use crate::dotnet::attrs::nullable::{annotation, is_compiler_noise};
use crate::dotnet::raw::node::Node;
use crate::model::*;
use serde_json::json;

/// Fills the extension, documentation, annotation and deprecation fields of a member symbol.
pub(crate) fn annotate_member(s: &mut Symbol, m: &Node, raw_vis: &str, vis_defaulted: bool) {
    if m.is_extension_method {
        s.ext.insert("extension".into(), json!(true));
    }
    if m.kind == "operator" {
        s.ext.insert("operator".into(), json!(true));
    }
    if raw_vis != "public" {
        s.ext.insert("accessibility".into(), json!(raw_vis));
    }
    if vis_defaulted {
        s.ext.insert("default_visibility".into(), json!(true));
    }
    s.ext.insert("kind".into(), json!(m.kind));
    s.ext.insert("id".into(), json!(m.uid));
    s.ext.insert("visibility".into(), json!(raw_vis));
    if m.attributes
        .iter()
        .any(|a| a.ty.ends_with("CompilerGeneratedAttribute"))
    {
        s.ext.insert("compiler_generated".into(), json!(true));
    }
    s.docs = m.summary.clone().filter(|d| !d.is_empty());
    s.annotations = m
        .attributes
        .iter()
        .filter(|a| !is_compiler_noise(a))
        .map(annotation)
        .collect();
    s.deprecated = deprecation(&m.attributes);
    s.internal = hidden_from_editor(&m.attributes);
}

/// Sets the modifiers of a member, leaving out `async`, which is recorded as an extension flag.
pub(crate) fn attach_modifiers(s: &mut Symbol, mods: &[String]) {
    s.modifiers = mods
        .iter()
        .filter(|x| x.as_str() != "async")
        .cloned()
        .collect();
    if mods.iter().any(|x| x == "async") {
        s.ext.insert("async".into(), json!(true));
    }
}
