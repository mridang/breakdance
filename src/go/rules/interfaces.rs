//! Interface rules: a type that stops implementing a public interface, and an interface that gains
//! an exported method.

use super::hit::{Hit, hit, public_pairs};
use super::side::Side;
use super::symbol::Symbol;

pub(crate) fn interface_no_longer_implements(old: &Side, new: &Side) -> Vec<Hit> {
    let pairs = public_pairs(old, new);
    let interfaces: Vec<&Symbol> = pairs
        .iter()
        .filter(|(s, _)| s.source_kind == "interface")
        .map(|(s, _)| *s)
        .collect();
    let mut hits = Vec::new();
    for (t, _) in pairs
        .iter()
        .filter(|(s, _)| matches!(s.source_kind.as_str(), "type_alias" | "struct"))
    {
        for i in &interfaces {
            if old.implements(&t.qualified, &i.qualified)
                && !new.implements(&t.qualified, &i.qualified)
            {
                hits.push(hit(t, t, i.qualified.clone()));
            }
        }
    }
    hits
}

pub(crate) fn interface_method_added(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in public_pairs(old, new) {
        if o.source_kind != "interface" || n.source_kind != "interface" {
            continue;
        }
        let before = old.methods.get(&o.qualified);
        let Some(after) = new.methods.get(&n.qualified) else {
            continue;
        };
        for name in after {
            let exported = name.starts_with(char::is_uppercase);
            if exported && !before.is_some_and(|b| b.contains(name)) {
                hits.push(hit(n, n, name.clone()));
            }
        }
    }
    hits
}
