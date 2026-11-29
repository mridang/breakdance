//! Pass two: builds the symbols of one TypeDoc node and its children, dispatching by node kind.

use super::*;

impl<'a> Ctx<'a> {
    /// Pass 2: build symbols. `members` is false for re-export stubs; `alias` renames the node.
    pub(crate) fn emit(
        &mut self,
        node: &'a Value,
        parent: Option<(&str, u64)>,
        members: bool,
        alias: Option<&str>,
    ) {
        let k = kind_of(node);
        let is_alias = alias.is_some();
        let name = alias.unwrap_or_else(|| name_of(node));
        if k == REFERENCE {
            return self.emit_reference(node, parent, name);
        }
        let path = child_path(parent, name, node);
        let pid = parent.map(|p| p.0);
        self.cur = Some(path.clone());
        let uid = match k {
            FUNCTION | METHOD | CONSTRUCTOR => {
                let in_interface = parent.is_some_and(|p| p.1 == INTERFACE);
                self.emit_callables(node, (pid, in_interface), (&path, name), is_alias)
            }
            ACCESSOR => self.emit_accessor(node, pid, (&path, name), is_alias),
            _ => match self.emit_declaration(node, pid, (&path, name), is_alias) {
                Some(uid) => uid,
                None => return,
            },
        };
        if members {
            self.emit_members(node, k, &uid);
            for c in list(node, "children") {
                self.emit(c, Some((&uid, k)), true, None);
            }
        }
        self.cur = None;
    }
}
