//! Works out whether a class is a protocol, an enum, a struct-like or a plain class, and emits a
//! class with its bases and its own members. The public members it inherits from bases on the
//! pages are emitted by `inherit`.

use super::Ctx;
use super::ext::{put_labels, stash};
use super::member_cx::MemberCx;
use super::name::Name;
use crate::languages::python::html::{Item, Object};
use crate::model::{Kind, Supertype};
use std::collections::BTreeSet;

impl<'a> Ctx<'a> {
    pub(super) fn class_kind(&self, node: &Object, scope: &str, depth: u32) -> Kind {
        for bt in node.item.bases() {
            let resolved = self.resolve_name(scope, bt).unwrap_or_else(|| bt.clone());
            match Name(&resolved).last() {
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
        let mut s = Self::base_symbol(path, kind, node, parent, public);
        s.deprecated = node.deprecation();
        if node.has_label("dataclass") {
            s.modifiers.push("dataclass".into());
        }
        for b in node.item.bases() {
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
            let member_public = public && !Name(n).is_private();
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
}
