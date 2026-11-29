//! Members of a public container that the new side no longer has, declared or inherited.

use super::facts::{Side, Sym};

/// The members of public containers (declared or inherited, as `jmem` gives them) whose
/// signature the new side no longer has in the same container, for which `keep` holds. `keep`
/// gets the member and whether the container declares it itself. Yields the container's
/// qualified name and the member.
pub(crate) fn gone<'a>(
    old: &'a Side,
    new: &'a Side,
    keep: impl Fn(&Sym, bool) -> bool + 'a,
) -> Vec<(&'a str, &'a Sym)> {
    let mut out = Vec::new();
    for container in old.symbols() {
        if !old.is_public(&container.qualified) {
            continue;
        }
        let c = container.qualified.as_str();
        for member in old.members(c) {
            let Some(sym) = old.get(&member.id) else {
                continue;
            };
            let own = sym.parent.as_deref() == Some(c);
            if keep(sym, own) && !new.has_member(c, &member.sig) {
                out.push((c, sym));
            }
        }
    }
    out
}

/// The symbols to report for a removal: the member itself for a member the container declares,
/// or the container itself for one it inherited (`inherited`), since the container lost it.
pub(crate) fn removal(
    old: &Side,
    new: &Side,
    keep: impl Fn(&Sym, bool) -> bool,
    inherited: bool,
) -> Vec<String> {
    gone(old, new, keep)
        .into_iter()
        .map(|(c, sym)| {
            if inherited {
                c.to_string()
            } else {
                sym.qualified.clone()
            }
        })
        .collect()
}
