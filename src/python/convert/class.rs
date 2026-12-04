//! Works out whether a class is a protocol, an enum, a struct-like or a plain class, and emits a
//! class with its bases, its members and the public members it inherits from bases on the pages.

use super::Ctx;
use super::deprecation::deprecation;
use super::ext::{put_labels, set_inherited_from, stash};
use super::helpers::{is_dunder, last_seg, underscore_private};
use super::symbol::{MemberCx, base_symbol, has_label};
use crate::model::{Kind, Supertype};
use crate::python::html::{Item, Object};
use std::collections::BTreeSet;

/// The bases a class object names, as written. Other objects have none.
pub(super) fn bases_of(o: &Object) -> &[String] {
    match &o.item {
        Item::Class { bases } => bases,
        _ => &[],
    }
}

impl<'a> Ctx<'a> {
    pub(super) fn class_kind(&self, node: &Object, scope: &str, depth: u32) -> Kind {
        for bt in bases_of(node) {
            let resolved = self.resolve_name(scope, bt).unwrap_or_else(|| bt.clone());
            match last_seg(&resolved) {
                "Protocol" => return Kind::Protocol,
                "Enum" | "IntEnum" | "StrEnum" | "Flag" | "IntFlag" | "ReprEnum" => {
                    return Kind::Enum;
                }
                "NamedTuple" | "TypedDict" => return Kind::Struct,
                _ => {}
            }
            if depth < 16
                && let Some(bn) = self.index.get(&resolved).copied()
                && matches!(bn.item, Item::Class { .. })
            {
                let bscope = self.module_of(&resolved);
                if self.class_kind(bn, &bscope, depth + 1) == Kind::Enum {
                    return Kind::Enum;
                }
            }
        }
        Kind::Class
    }

    pub(super) fn emit_class(
        &mut self,
        path: &str,
        node: &'a Object,
        parent: &str,
        scope: &str,
        public: bool,
    ) {
        let kind = self.class_kind(node, scope, 0);
        let mut s = base_symbol(path, kind, node, parent, public);
        s.deprecated = deprecation(node.docs.as_deref());
        if has_label(node, "dataclass") {
            s.modifiers.push("dataclass".into());
        }
        for b in bases_of(node) {
            s.supertypes.push(Supertype {
                relation: "extends".into(),
                ty: self.type_ref(scope, b),
            });
        }
        put_labels(&mut s, node);
        stash(&mut s, node);
        self.out.push(s);

        let is_enum = kind == Kind::Enum;
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for (n, c) in &node.members {
            seen.insert(n.clone());
            let cpath = format!("{path}.{n}");
            let member_public = public && !underscore_private(n);
            let cx = MemberCx::Class {
                enum_class: is_enum,
            };
            self.emit_member(&cpath, c, path, scope, member_public, cx);
        }
        let mut visited: BTreeSet<String> = BTreeSet::from([path.to_string()]);
        self.inherit(
            path,
            node,
            scope,
            public,
            is_enum,
            &mut seen,
            &mut visited,
            0,
        );
    }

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
        for bt in bases_of(node) {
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
                if underscore_private(n) || (is_dunder(n) && n != "__init__") {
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
