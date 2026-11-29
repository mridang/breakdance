//! Type-variable detection and the origin (builtin, internal, external, ...) of a name.

use super::*;

impl<'a> Ctx<'a> {
    /// Whether `name`, used inside module `scope`, is a type variable in scope.
    pub(super) fn is_type_var(&mut self, scope: &str, name: &str) -> bool {
        if self
            .tparams
            .iter()
            .any(|layer| layer.iter().any(|n| n == name))
        {
            return true;
        }
        let module = self.index.get(scope).copied();
        module
            .and_then(members)
            .and_then(|m| m.get(name))
            .is_some_and(is_typevar_decl)
    }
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
