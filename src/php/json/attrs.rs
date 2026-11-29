//! Visibility and annotation helpers: the model visibility of a member and the attribute strings of a
//! declaration.

use crate::model::*;
use crate::php::json::literal::*;
use crate::php::json::members::*;

/// Maps a PHP visibility word to the model visibility; an unknown word is public.
pub(crate) fn vis(s: &str) -> Visibility {
    match s {
        "public" => Visibility::Public,
        "protected" => Visibility::Protected,
        "private" => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

/// Each attribute of a symbol as `#[Name]`, or `#[Name(args)]` when it has arguments.
pub(crate) fn annotations(attrs: &[Attr]) -> Vec<String> {
    attrs
        .iter()
        .map(|a| {
            let empty = a.args.is_null()
                || a.args.as_array().is_some_and(|x| x.is_empty())
                || a.args.as_object().is_some_and(|x| x.is_empty());
            if empty {
                format!("#[{}]", a.name)
            } else {
                format!("#[{}({})]", a.name, php_literal(&a.args))
            }
        })
        .collect()
}
