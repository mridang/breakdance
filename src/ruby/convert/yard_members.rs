//! Reads one YARD object's namespace, constants, attributes and methods into the merge, in that
//! order.

use super::docs::clean_doc;
use super::ext::put;
use super::filter::vis;
use super::merge::{AAcc, MAcc, Merge, sep};
use super::namespace::namespace;
use crate::model::{Kind, Symbol};
use crate::ruby::dump::{YMethod, YObj};
use crate::ruby::text::strip_abs;
use serde_json::json;

/// Merges one YARD class or module, `o`, into the symbols and pending entries of the merge.
pub(crate) fn yard_object<'a>(m: &mut Merge<'a>, o: &'a YObj) {
    let id = strip_abs(o.path.as_deref().unwrap()).to_string();
    namespace(m, &id, o);
    constants(m, &id, o);
    attributes(m, &id, o);
    methods(m, &id, o);
}

/// Adds the constants of `o` as public constant symbols under `id`.
fn constants(m: &mut Merge<'_>, id: &str, o: &YObj) {
    for c in &o.constants {
        let cid = format!("{id}::{}", c.name);
        let mut cs = Symbol::new(&cid, Kind::Constant, &c.name);
        cs.visibility = vis(c.visibility.as_deref());
        if let Some(v) = &c.visibility {
            cs.ext.insert("visibility".into(), json!(v));
        }
        cs.value = c.value.clone();
        let cd = c.docstring.clone().unwrap_or_default();
        cs.docs = clean_doc(&cd);
        cs.internal = cd.contains(":nodoc:");
        m.syms.insert(cid, cs);
    }
}

/// Records the attributes of `o` as pending property entries under `id`.
fn attributes<'a>(m: &mut Merge<'a>, id: &str, o: &'a YObj) {
    for a in &o.attributes {
        let stat = a.scope.as_deref() == Some("class");
        let key = format!("{id}{}{}", sep(stat), a.name);
        let e: &mut AAcc<'a> = m.aacc.entry(key).or_default();
        e.owner = id.to_string();
        e.name = a.name.clone();
        e.stat = stat;
        e.read |= a.read;
        e.write |= a.write;
        if let Some(sc) = &a.scope {
            put(&mut e.extra, "scope", json!(sc));
        }
        if a.read {
            put(&mut e.extra, "read", json!(true));
        }
        if a.write {
            put(&mut e.extra, "write", json!(true));
        }
    }
}

/// Records the methods of `o`: accessor methods feed their attribute, the rest become pending
/// method entries.
fn methods<'a>(m: &mut Merge<'a>, id: &str, o: &'a YObj) {
    for mt in &o.methods {
        let stat = mt.scope.as_deref() == Some("class");
        if mt.attr {
            push_accessor(m, id, mt, stat);
            continue;
        }
        let key = format!("{id}{}{}", sep(stat), mt.name);
        let e: &mut MAcc<'a> = m.macc.entry(key).or_insert(MAcc {
            owner: id.to_string(),
            name: mt.name.clone(),
            stat,
            yard: None,
            rbs: vec![],
        });
        e.yard = Some(mt);
        if let Some(old) = &mt.alias_of {
            m.aliases
                .push((id.to_string(), mt.name.clone(), old.clone()));
        }
    }
}

/// Adds an accessor method (`attr_*`) to the attribute it belongs to, as its reader or its writer.
fn push_accessor<'a>(m: &mut Merge<'a>, id: &str, mt: &'a YMethod, stat: bool) {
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
