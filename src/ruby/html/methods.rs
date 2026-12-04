//! Reads a page's method and attribute entries, expanding each attribute into its reader and
//! writer.

use super::entry::read_member;
use super::heading::heading_params;
use super::helpers::{kid, sel};
use super::member::{Member, attribute_of};
use super::page::VisMap;
use crate::ruby::dump::{YAttr, YMethod};
use scraper::ElementRef;

/// Reads every method and attribute entry of the page's content, for the class or module `name`.
pub(crate) fn read_methods(
    content: ElementRef,
    name: &str,
    vis_of: &VisMap,
) -> (Vec<YMethod>, Vec<YAttr>) {
    let mut methods: Vec<YMethod> = vec![];
    let mut attributes: Vec<YAttr> = vec![];
    for d in content.select(&sel(".method_details")) {
        let Some(h3) = kid(d, "signature") else {
            continue;
        };
        let Some(strong) = h3.select(&sel("strong")).next() else {
            continue;
        };
        let member = read_member(d, h3, strong, vis_of);
        if member.attr {
            push_attribute(&member, name, &mut methods, &mut attributes);
        } else {
            push_method(&member, name, &mut methods);
        }
    }
    (methods, attributes)
}

/// Records an attribute, and its reader and writer as methods (a writer is listed once as `name=`).
fn push_attribute(m: &Member, name: &str, methods: &mut Vec<YMethod>, attributes: &mut Vec<YAttr>) {
    let (attr, read, write) = attribute_of(m);
    let base = attr.name.clone();
    attributes.push(attr);
    for (on, n) in [(read, base.clone()), (write, format!("{base}="))] {
        if on {
            methods.push(YMethod {
                path: Some(format!("{name}{}{n}", m.sep)),
                name: n,
                scope: Some(m.scope.into()),
                visibility: m.vis.clone(),
                file: m.file.clone(),
                line: m.line,
                attr: true,
                explicit: Some(true),
                deprecated: m.deprecated,
                docstring: m.doc.clone(),
                tags: m.tags.clone(),
                ..Default::default()
            });
        }
    }
}

/// Records a plain method, and one copy of it for each alias listed under its heading.
fn push_method(m: &Member, name: &str, methods: &mut Vec<YMethod>) {
    let method = YMethod {
        path: Some(format!("{name}{}{}", m.sep, m.member)),
        name: m.member.clone(),
        scope: Some(m.scope.into()),
        visibility: m.vis.clone(),
        file: m.file.clone(),
        line: m.line,
        params: heading_params(&m.rest),
        explicit: Some(true),
        deprecated: m.deprecated,
        docstring: m.doc.clone(),
        tags: m.tags.clone(),
        ..Default::default()
    };
    for alias in &m.aliases {
        methods.push(YMethod {
            name: alias.clone(),
            alias_of: Some(m.member.clone()),
            ..method.clone()
        });
    }
    methods.push(method);
}
