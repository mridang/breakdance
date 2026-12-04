//! Name resolution inside the page objects: the dotted-path index and the lookups it serves.

use super::Ctx;
use super::names::{BUILTINS, STDLIB};
use crate::languages::python::html::{Item, Object};
use crate::model::Origin;

impl<'a> Ctx<'a> {
    /// Indexes an object and its members by dotted path.
    pub(super) fn index_object(&mut self, path: &str, node: &'a Object) {
        self.index.insert(path.to_string(), node);
        for (n, c) in &node.members {
            self.index_object(&format!("{path}.{n}"), c);
        }
    }

    /// The module a dotted path lies in: the path itself, or its nearest enclosing module.
    pub(super) fn module_of(&self, path: &str) -> String {
        let mut p = path.to_string();
        loop {
            if self
                .index
                .get(&p)
                .is_some_and(|n| matches!(n.item, Item::Module))
            {
                return p;
            }
            match p.rfind('.') {
                Some(i) => p.truncate(i),
                None => return p,
            }
        }
    }

    /// Resolves a dotted name used inside module `scope` to the path of that module's member.
    /// Imports are not on a page, so a name resolves only through the module's own members.
    pub(super) fn resolve_name(&self, scope: &str, dotted: &str) -> Option<String> {
        let mut parts = dotted.splitn(2, '.');
        let first = parts.next()?;
        let module = self.index.get(scope)?;
        if !module.members.contains_key(first) {
            return None;
        }
        Some(match parts.next() {
            Some(rest) => format!("{scope}.{first}.{rest}"),
            None => format!("{scope}.{first}"),
        })
    }

    /// Whether `root` is the root of an analysed module.
    pub(super) fn is_own(&self, root: &str) -> bool {
        self.roots.iter().any(|r| r == root)
    }

    /// The origin of a dotted name used inside module `scope`, and its target when the pages
    /// hold the object.
    pub(super) fn origin_of(&self, scope: &str, dotted: &str) -> (Origin, Option<String>) {
        let head = dotted.split('.').next().unwrap_or("");
        if let Some(path) = self.resolve_name(scope, dotted) {
            if self.index.contains_key(&path) {
                return (Origin::Internal, Some(path));
            }
            let root = path.split('.').next().unwrap_or("");
            if self.is_own(root) {
                return (Origin::Internal, None);
            }
            if STDLIB.contains(&root) {
                return (Origin::Builtin, None);
            }
            return (Origin::External, None);
        }
        if BUILTINS.contains(&dotted) {
            (Origin::Builtin, None)
        } else if self.is_own(head) {
            (Origin::Internal, None)
        } else if STDLIB.contains(&head) {
            (Origin::Builtin, None)
        } else {
            (Origin::Unknown, None)
        }
    }
}
