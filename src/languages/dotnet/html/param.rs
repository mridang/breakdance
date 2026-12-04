//! One parameter of a member or delegate, read from its C# declaration and its uid.

use super::links::Links;
use super::member_uid::MemberUid;
use super::typed::Typed;
use crate::languages::dotnet::text::brackets::skip_attrs;
use crate::languages::dotnet::text::leading::param_list;
use crate::languages::dotnet::text::split::{split_args, top_level_eq};

/// A parameter: its name, its modifier keyword (`ref`, `this`, ...) and its type.
pub(crate) struct Param {
    pub(crate) name: String,
    pub(crate) modifier: Option<String>,
    pub(crate) ty: Typed,
}

impl Param {
    /// The parameters of a member that takes a list. Ids come from the uid where its parameter
    /// count agrees with the declaration, else from the displayed types. Empty when the member
    /// takes no list.
    pub(crate) fn list(
        uid: &str,
        kind: &str,
        rest: &str,
        links: &Links,
        scope: &[String],
    ) -> Vec<Self> {
        let takes = matches!(kind, "constructor" | "method" | "operator")
            || (kind == "property" && rest.contains("this["));
        let Some(items) = takes.then(|| param_list(rest).map(split_args)).flatten() else {
            return vec![];
        };
        let from_uid = MemberUid(uid).params().filter(|u| u.len() == items.len());
        items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let (modifier, text, name) = parts(item);
                let uid = match &from_uid {
                    Some(u) => u[i].clone(),
                    None => super::type_text::TypeText::uid(&text, links, scope),
                };
                Self {
                    name,
                    modifier,
                    ty: Typed { text, uid },
                }
            })
            .collect()
    }

    /// Whether this is the receiver of an extension method.
    pub(crate) fn is_this(&self) -> bool {
        self.modifier.as_deref() == Some("this")
    }
}

/// Modifier, displayed type and name of one parameter of a declaration.
fn parts(item: &str) -> (Option<String>, String, String) {
    let s = skip_attrs(item).trim();
    let mut s = top_level_eq(s).map_or(s, |e| s[..e].trim_end());
    let mut modifier = None;
    loop {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let tok = &s[..end];
        if !matches!(tok, "ref" | "out" | "in" | "params" | "this" | "scoped") {
            break;
        }
        modifier.get_or_insert_with(|| tok.to_string());
        s = s[end..].trim_start();
    }
    let (ty, name) = match s.rfind(char::is_whitespace) {
        Some(i) => (s[..i].trim(), s[i..].trim()),
        None => ("", s),
    };
    (
        modifier,
        ty.to_string(),
        name.trim_start_matches('@').to_string(),
    )
}
