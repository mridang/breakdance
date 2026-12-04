//! The receiver of a method, written as the first parameter: `self`, `&self`, `&mut self` or
//! `self: T`.

/// The spelling of a receiver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Receiver {
    Value,
    Ref,
    RefMut,
    Typed,
}

impl Receiver {
    /// The receiver kind a parameter spells, if it is a receiver at all.
    pub(crate) fn of(param: &str) -> Option<Self> {
        let words: Vec<String> = param
            .split_whitespace()
            .map(|w| {
                if w.starts_with("&'") {
                    "&".to_string()
                } else {
                    w.to_string()
                }
            })
            .collect();
        let s = words.join(" ");
        match s.as_str() {
            "self" | "mut self" => Some(Self::Value),
            "&self" | "& self" => Some(Self::Ref),
            "&mut self" | "& mut self" => Some(Self::RefMut),
            _ if s.starts_with("self:") || s.starts_with("mut self:") => Some(Self::Typed),
            _ => None,
        }
    }

    /// The word the extras carry for this receiver.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Value => "value",
            Self::Ref => "ref",
            Self::RefMut => "ref_mut",
            Self::Typed => "typed",
        }
    }
}

/// A method's receiver as written: its kind and the parameter's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelfParam {
    pub(crate) kind: Receiver,
    pub(crate) text: String,
}
