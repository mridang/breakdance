//! Emits modules and their members as symbols, depending on the kind of member.

use super::Ctx;
use super::ext::{raw_object, stash};
use super::member_cx::MemberCx;
use super::name::Name;
use crate::languages::python::html::{Item, Object};
use crate::model::{Kind, Symbol, Visibility};

impl<'a> Ctx<'a> {
    pub(super) fn emit_module(
        &mut self,
        path: &str,
        node: &'a Object,
        parent: Option<&str>,
        public: bool,
    ) {
        let name = Name(path).last().to_string();
        let mut s = Symbol::new(path, Kind::Package, &name);
        s.parent = parent.map(String::from);
        s.visibility = if public {
            Visibility::Public
        } else {
            Visibility::Private
        };
        s.internal = Name(&name).is_private();
        s.docs = node.docs.clone();
        stash(&mut s, node);
        if let Some(all) = node.members.get("__all__") {
            s.ext.insert("__all__".into(), raw_object(all));
        }
        self.out.push(s);
        for (n, c) in &node.members {
            if n == "__all__" {
                continue;
            }
            let cpath = format!("{path}.{n}");
            let member_public = !Name(n).is_private();
            self.emit_member(
                &cpath,
                c,
                path,
                path,
                public && member_public,
                MemberCx::Module,
            );
        }
    }

    pub(super) fn emit_member(
        &mut self,
        path: &str,
        node: &'a Object,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) {
        match &node.item {
            Item::Module => self.emit_module(path, node, Some(parent), public),
            Item::Class { .. } => self.emit_class(path, node, parent, scope, public),
            Item::Function { .. } => {
                let mut s = self.function_symbol(path, node, parent, scope, public, cx);
                stash(&mut s, node);
                self.out.push(s);
            }
            Item::Attribute { .. } => {
                let mut s = self.attribute_symbol(path, node, parent, scope, public, cx);
                stash(&mut s, node);
                self.out.push(s);
            }
        }
    }
}
