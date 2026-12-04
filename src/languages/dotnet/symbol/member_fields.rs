//! Adds the attributes, documentation, visibility and extension fields that a member symbol
//! carries.

use crate::languages::dotnet::attrs::deprecation::{deprecation, hidden_from_editor};
use crate::languages::dotnet::attrs::nullable::{annotation, is_compiler_noise};
use crate::languages::dotnet::ext;
use crate::languages::dotnet::raw::node::Node;
use crate::model::*;

/// Fills the extension, documentation, annotation and deprecation fields of a member symbol.
pub(crate) fn annotate_member(s: &mut Symbol, m: &Node, raw_vis: &str, vis_defaulted: bool) {
    if m.is_extension_method {
        ext::set(&mut s.ext, "extension", true);
    }
    if m.kind == "operator" {
        ext::set(&mut s.ext, "operator", true);
    }
    if raw_vis != "public" {
        ext::set(&mut s.ext, "accessibility", raw_vis);
    }
    if vis_defaulted {
        ext::set(&mut s.ext, "default_visibility", true);
    }
    ext::set(&mut s.ext, "kind", m.kind.clone());
    ext::set(&mut s.ext, "id", m.uid.clone());
    ext::set(&mut s.ext, "visibility", raw_vis);
    if m.attributes
        .iter()
        .any(|a| a.ty.ends_with("CompilerGeneratedAttribute"))
    {
        ext::set(&mut s.ext, "compiler_generated", true);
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
        ext::set(&mut s.ext, "async", true);
    }
}
