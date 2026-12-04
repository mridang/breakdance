//! An associated item of an impl or a trait: a method, function, associated type or constant.

use super::assoc_const::AssocConst;
use super::assoc_type::AssocType;
use super::callable::Callable;
use super::declared::Declared;
use super::draft::Draft;
use super::generic::Generic;
use super::impl_scope::ImplScope;
use super::node::{Node, Skip};
use super::reading::Found;
use super::scope::Scope;
use super::where_clause::WhereClause;
use crate::model::{Kind, Symbol, Visibility};

/// One `section` element of an impl or trait, whose id names the item.
pub(crate) struct AssocItem<'a>(pub(crate) Node<'a>);

impl AssocItem<'_> {
    const HEADING: &'static str = "h4.code-header";

    /// Reads the item into `found`. `ext` is the impl block a member of an impl belongs to;
    /// `provided` marks a trait's default method. A signature that does not parse is a gap.
    pub(crate) fn read(
        &self,
        sc: &Scope<'_>,
        path: &str,
        ext: Option<&ImplScope>,
        provided: bool,
        found: &mut Found,
    ) {
        let mid = self.0.attr("id");
        let name_part = mid
            .split_once('.')
            .map_or(mid.as_str(), |x| x.1)
            .to_string();
        let Some(h4) = self.0.first(Self::HEADING) else {
            return;
        };
        let text = h4.text(Skip::Where);
        let owner = format!("{path}::{name_part}");
        let mut draft = if mid.starts_with("associatedtype.") {
            AssocType(&text).draft(path, sc)
        } else if mid.starts_with("associatedconstant.") {
            AssocConst(&text).draft(path, sc)
        } else {
            let Some(c) = Callable::parse(&text) else {
                found.gap(&owner, "member signature not parsed");
                return;
            };
            let msc = sc.with(&Generic::names(&c.generics));
            let mut d = Draft::new(Symbol::new(
                format!("{path}::{}", c.name),
                Kind::Function,
                c.name.clone(),
            ));
            c.apply(&mut d.symbol, &mut d.extras, &msc);
            let declared = Declared {
                gens: c.generics,
                wheres: WhereClause(h4.where_clause()),
            };
            declared.apply(&mut d.symbol, &mut d.extras, &msc);
            d
        };
        let s = &mut draft.symbol;
        s.parent = Some(path.to_string());
        s.visibility = Visibility::Public;
        if provided {
            s.modifiers.push("default".into());
        }
        s.docs = self.0.docblock();
        s.deprecated = self.0.deprecated();
        draft.extras.impl_scope = ext.cloned();
        found.members.push(draft);
    }
}
