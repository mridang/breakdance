//! The members a class inherits from the bases that are classes on the pages: public functions and
//! attributes, walked depth first in declaration order.

use super::Ctx;
use super::ext::set_inherited_from;
use super::member_cx::MemberCx;
use super::name::Name;
use crate::languages::python::html::{Item, Object};
use std::collections::BTreeSet;

impl<'a> Ctx<'a> {
    /// Emits the public functions and attributes a class inherits from the bases of `node` that
    /// are classes on the pages, depth first in declaration order. A name the class or an earlier
    /// base already has is skipped.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn inherit(
        &mut self,
        class_path: &str,
        node: &'a Object,
        scope: &str,
        public: bool,
        is_enum: bool,
        seen: &mut BTreeSet<String>,
        visited: &mut BTreeSet<String>,
        depth: u32,
    ) {
        if depth > 16 {
            return;
        }
        for bt in node.item.bases() {
            let Some(resolved) = self.resolve_name(scope, bt) else {
                continue;
            };
            let Some(bn) = self.index.get(&resolved).copied() else {
                continue;
            };
            if !matches!(bn.item, Item::Class { .. }) || !visited.insert(resolved.clone()) {
                continue;
            }
            let bscope = self.module_of(&resolved);
            for (n, c) in &bn.members {
                let inheritable = matches!(c.item, Item::Function { .. } | Item::Attribute { .. });
                if seen.contains(n) || !inheritable {
                    continue;
                }
                let name = Name(n);
                if name.is_private() || (name.is_dunder() && n != "__init__") {
                    continue;
                }
                seen.insert(n.clone());
                let cpath = format!("{class_path}.{n}");
                let start = self.out.len();
                let cx = MemberCx::Class {
                    enum_class: is_enum,
                };
                self.emit_member(&cpath, c, class_path, &bscope, public, cx);
                set_inherited_from(&mut self.out[start..], &format!("{resolved}.{n}"));
            }
            self.inherit(
                class_path,
                bn,
                &bscope,
                public,
                is_enum,
                seen,
                visited,
                depth + 1,
            );
        }
    }
}
