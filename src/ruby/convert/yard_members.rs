//! Reads one YARD object's namespace, constants, attributes and methods into the merge, in that
//! order.

use super::merge::{AAcc, MAcc, Merge, sep};
use super::namespace::namespace;
use super::yard_consts::{attributes, constants, members};
use crate::base::html::Entry;
use crate::ruby::dump::{RbSig, Scope};
use crate::ruby::text::strip_abs;

/// Merges one YARD class or module, `o`, into the symbols and pending entries of the merge.
pub(crate) fn yard_object<'a>(m: &mut Merge<'a>, o: &'a Entry<RbSig>) {
    let id = strip_abs(&o.path).to_string();
    namespace(m, &id, o);
    constants(m, &id, o);
    attributes(m, &id, o);
    methods(m, &id, o);
}

/// Records the methods of `o`: accessor methods feed their attribute, the rest become pending
/// method entries, each also under every alias listed for it.
fn methods<'a>(m: &mut Merge<'a>, id: &str, o: &'a Entry<RbSig>) {
    for mt in members(o, "method") {
        let stat = mt.sig.scope == Scope::Class;
        if mt.sig.accessor {
            push_accessor(m, id, mt, stat);
            continue;
        }
        for alias in &mt.sig.aliases {
            push_method(m, id, mt, alias, stat);
            m.aliases
                .push((id.to_string(), alias.clone(), mt.name.clone()));
        }
        push_method(m, id, mt, &mt.name, stat);
    }
}

/// Makes `mt` the pending method entry named `name`.
fn push_method<'a>(m: &mut Merge<'a>, id: &str, mt: &'a Entry<RbSig>, name: &str, stat: bool) {
    let e: &mut MAcc<'a> = m
        .macc
        .entry(format!("{id}{}{name}", sep(stat)))
        .or_insert(MAcc {
            owner: id.to_string(),
            name: name.to_string(),
            stat,
            yard: None,
            rbs: vec![],
        });
    e.yard = Some(mt);
}

/// Adds an accessor method (`attr_*`) to the attribute it belongs to, as its reader or its writer.
fn push_accessor<'a>(m: &mut Merge<'a>, id: &str, mt: &'a Entry<RbSig>, stat: bool) {
    let base = mt.name.trim_end_matches('=').to_string();
    let key = format!("{id}{}{base}", sep(stat));
    let e: &mut AAcc<'a> = m.aacc.entry(key).or_default();
    e.owner = id.to_string();
    e.name = base;
    e.stat = stat;
    if mt.name.ends_with('=') {
        e.write = true;
    } else {
        e.read = true;
    }
    e.methods.push(mt);
}
