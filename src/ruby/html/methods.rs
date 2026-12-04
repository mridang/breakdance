//! Reads a page's method and attribute entries, expanding each attribute into its reader and
//! writer.

use super::entry::read_member;
use super::heading::heading_params;
use super::helpers::{kid, sel};
use super::member::{Member, attribute_of};
use super::page::VisMap;
use crate::base::html::Entry;
use crate::ruby::dump::RbSig;
use scraper::ElementRef;

/// Reads every method and attribute entry of the page's content, for the class or module `name`.
pub(crate) fn read_methods(content: ElementRef, name: &str, vis_of: &VisMap) -> Vec<Entry<RbSig>> {
    let mut out = vec![];
    for d in content.select(&sel(".method_details")) {
        let Some(h3) = kid(d, "signature") else {
            continue;
        };
        let Some(strong) = h3.select(&sel("strong")).next() else {
            continue;
        };
        let member = read_member(d, h3, strong, vis_of);
        if member.attr {
            push_attribute(&member, name, &mut out);
        } else {
            out.push(method(&member, name));
        }
    }
    out
}

/// Records an attribute, and its reader and writer as methods (a writer is listed once as `name=`).
fn push_attribute(m: &Member, name: &str, out: &mut Vec<Entry<RbSig>>) {
    let (base, read, write) = attribute_of(m);
    let sig = RbSig {
        scope: m.scope,
        read,
        write,
        ..Default::default()
    };
    let mut attr = Entry::new("attribute", format!("{name}{}{base}", m.sep), vec![], sig);
    attr.name = base.clone();
    out.push(attr);
    for (on, n) in [(read, base.clone()), (write, format!("{base}="))] {
        if on {
            out.push(m.entry(name, n, true));
        }
    }
}

/// Reads a plain method, with the aliases listed under its heading.
fn method(m: &Member, name: &str) -> Entry<RbSig> {
    let mut e = m.entry(name, m.member.clone(), false);
    e.sig.params = heading_params(&m.rest);
    e.sig.aliases = m.aliases.clone();
    e
}
