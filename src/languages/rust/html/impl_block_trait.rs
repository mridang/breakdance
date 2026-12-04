//! The trait case of an impl block: the trait it implements, negative or not, and its members.

use super::generic::Generic;
use super::impl_block::ImplBlock;
use super::impl_header::ImplHeader;
use super::node::Skip;
use super::scope::Scope;
use super::text::Text;
use super::trait_impl::TraitImpl;
use crate::model::Supertype;

impl ImplBlock<'_> {
    /// Records the trait this block implements as a supertype, and its entry in `list`.
    pub(crate) fn trait_impl(
        &self,
        sc: &Scope<'_>,
        supertypes: &mut Vec<Supertype>,
        list: &mut Vec<TraitImpl>,
    ) {
        let Some(h3) = self.heading() else {
            return;
        };
        let hdr = ImplHeader::parse(&h3.text(Skip::Where));
        let negative = hdr.rest.starts_with('!');
        let rest = hdr.rest.trim_start_matches('!').trim_start();
        let Some(i) = Text(rest).find_top(" for ") else {
            return;
        };
        let trait_text = rest[..i].trim().to_string();
        let isc = sc.with(&Generic::names(&Generic::list(&hdr.generics)));
        supertypes.push(Supertype {
            relation: if negative {
                "not_implements"
            } else {
                "implements"
            }
            .into(),
            ty: isc.type_ref(&trait_text),
        });
        let items = self
            .members()
            .into_iter()
            .map(|m| {
                m.attr("id")
                    .split_once('.')
                    .map_or(String::new(), |x| x.1.to_string())
            })
            .collect();
        list.push(TraitImpl {
            trait_text,
            generics: hdr.generics,
            wheres: h3.where_clause(),
            items,
        });
    }
}
