//! A function declaration or a method heading, with its modifiers, generics, parameters and return
//! type read out of the declaration text.

use super::generic::Generic;
use super::param_list::ParamList;
use super::text::Text;
use crate::base::html::collapse_whitespace;

pub(crate) struct Callable {
    pub(crate) modifiers: Vec<String>,
    pub(crate) name: String,
    pub(crate) generics: Vec<Generic>,
    pub(crate) params: ParamList,
    pub(crate) ret: Option<String>,
}

impl Callable {
    /// Reads a declaration such as `pub unsafe extern "C" fn name<T>(a: T) -> u8`; none when the
    /// text is not one.
    pub(crate) fn parse(decl: &str) -> Option<Self> {
        let t = collapse_whitespace(decl);
        let (head, rest) = match t.strip_prefix("fn ") {
            Some(r) => ("", r),
            None => t.split_once(" fn ")?,
        };
        let mut modifiers = vec![];
        let mut words = head.split_whitespace();
        while let Some(w) = words.next() {
            match w {
                "const" | "async" | "unsafe" | "default" => modifiers.push(w.to_string()),
                "extern" => {
                    let abi = words.next().unwrap_or("\"C\"");
                    modifiers.push(format!("extern {abi}"));
                }
                _ => {}
            }
        }
        let name_len = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let name = rest[..name_len].to_string();
        let (generics, after) = Generic::leading(&rest[name_len..]);
        let after = after.trim_start();
        if !after.starts_with('(') {
            return None;
        }
        let close = Text(after).matching(0)?;
        let params = ParamList(Text(&after[1..close]).split_top(','));
        let tail = after[close + 1..].trim_start();
        let ret = tail
            .strip_prefix("->")
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty());
        Some(Self {
            modifiers,
            name,
            generics,
            params,
            ret,
        })
    }
}
