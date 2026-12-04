//! Classifies the base name of a type: builtin, type parameter, internal, external or unknown.

use super::builtins::BUILTINS;
use super::context::Ctx;
use crate::model::Origin;
use crate::ruby::text::strip_abs;

impl Ctx {
    /// Classifies a base name (no brackets) written in the scope `scope`, with the type parameters
    /// `tv` in scope.
    pub(crate) fn base_origin(
        &self,
        base: &str,
        scope: &str,
        tv: &[String],
    ) -> (Origin, Option<String>) {
        let b = base.trim();
        let first = b.chars().next().unwrap_or(' ');
        if matches!(first, ':' if !b.starts_with("::"))
            || matches!(first, '"' | '\'' | '^' | '{' | '[' | '`')
            || first.is_ascii_digit()
            || first == '-'
        {
            return (Origin::Builtin, None);
        }
        if tv.iter().any(|t| t == b) {
            return (Origin::TypeParam, None);
        }
        if let Some(t) = self.resolve(b, scope) {
            return (Origin::Internal, Some(t));
        }
        let s = strip_abs(b);
        if BUILTINS.contains(&s) || s.starts_with('_') {
            return (Origin::Builtin, None);
        }
        let head = s.split("::").next().unwrap_or(s);
        let scope_head = scope.split("::").next().unwrap_or(scope);
        let own_root = self.root.as_deref();
        if own_root == Some(head) || (!b.starts_with("::") && own_root == Some(scope_head)) {
            return (Origin::Internal, None);
        }
        if b.starts_with("::") && own_root.is_some() {
            return (Origin::External, None);
        }
        (Origin::Unknown, None)
    }
}
