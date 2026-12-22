//! Whether an annotation change keeps every value the old annotation accepted. Griffe's diff never
//! compares annotations, so the Python rules that do share this reading of a widened annotation.

use super::Lineage;
use crate::base::html::Brackets;

/// An annotation's text before and after a change, when the two differ.
pub(crate) struct Annotation<'a> {
    from: &'a str,
    to: &'a str,
}

impl<'a> Annotation<'a> {
    /// The change from one annotation text to another, or `None` when the texts are the same or
    /// spell the same type, such as `List[int]` and `list[int]`, or `Optional[int]` and
    /// `int | None`.
    pub(crate) fn between(from: &'a str, to: &'a str) -> Option<Self> {
        (from != to && spelled(from) != spelled(to)).then_some(Self { from, to })
    }

    /// Whether the new text only widens the old one to `T | None` or `Optional[T]`, which keeps
    /// every value the old annotation accepted.
    pub(crate) fn widens(&self) -> bool {
        self.to == format!("{} | None", self.from) || self.to == format!("Optional[{}]", self.from)
    }

    /// Whether the new text only narrows the old one: the old text is `T | None` or `Optional[T]`
    /// and the new text is `T`, or the new text is a union of some members of the old union, such
    /// as `Union[int, str]` to `int`. Every value the new annotation accepts was accepted before.
    pub(crate) fn narrows(&self) -> bool {
        if self.from == format!("{} | None", self.to)
            || self.from == format!("Optional[{}]", self.to)
        {
            return true;
        }
        let (old, new) = (members(self.from), members(self.to));
        new.len() < old.len() && new.iter().all(|m| old.contains(m))
    }

    /// Whether the new text is `Any`, which accepts every value the old text did.
    pub(crate) fn widens_to_any(&self) -> bool {
        matches!(
            self.to,
            "Any" | "typing.Any" | "typing_extensions.Any" | "object"
        )
    }

    /// Whether every member of the new text is a member of the old one or a class of the old one's
    /// lineage, as `narrower` says, so the new annotation only narrows to a subclass.
    pub(crate) fn narrows_to_subclass(&self, lineage: &Lineage<'_>) -> bool {
        let (old, new) = (members(self.from), members(self.to));
        !new.is_empty()
            && new
                .iter()
                .all(|n| old.iter().any(|o| o == n || lineage.narrower(n, o)))
    }

    /// Whether every member of the old text is a member of the new one or has a class of the new
    /// one's lineage above it, as `wider` says, so a parameter still takes what it took.
    pub(crate) fn widens_to_superclass(&self, lineage: &Lineage<'_>) -> bool {
        let (old, new) = (members(self.from), members(self.to));
        !old.is_empty()
            && old
                .iter()
                .all(|o| new.iter().any(|n| o == n || lineage.wider(o, n)))
    }

    /// Whether the old text is `Any` or `object`, which every value satisfies, so any other new
    /// text only narrows it: a function that returned `Any` and now returns `int` keeps every
    /// value a caller could have relied on being usable.
    pub(crate) fn narrows_from_any(&self) -> bool {
        is_top(self.from) && !is_top(self.to)
    }

    /// Whether every member of the old text is a member of the new one or a standard collection
    /// the new member generalises with the same type arguments, such as `List[int]` to
    /// `Sequence[int]`, so a parameter still takes what it took.
    pub(crate) fn widens_collection(&self) -> bool {
        generalises(self.to, self.from)
    }

    /// Whether every member of the new text is a member of the old one or a standard collection
    /// the old member generalises with the same type arguments, such as `Sequence[int]` to
    /// `List[int]`, so a return only narrows.
    pub(crate) fn narrows_collection(&self) -> bool {
        generalises(self.from, self.to)
    }

    /// Whether the new text is a union that keeps every member of the old text, such as `str` to
    /// `Union[str, bytes]` or `str | bytes`. A parameter that accepts more types still takes every
    /// argument the old one did.
    pub(crate) fn widens_union(&self) -> bool {
        let (old, new) = (members(self.from), members(self.to));
        new.len() > old.len() && old.iter().all(|m| new.contains(m))
    }
}

/// Whether the text is `Any` or `object`.
fn is_top(text: &str) -> bool {
    matches!(
        text.trim(),
        "Any" | "typing.Any" | "typing_extensions.Any" | "object"
    )
}

/// The standard collections each one is a subtype of, by their normal names. Only supertypes that
/// take the same type arguments are listed, so the arguments can be compared as written.
const SUBTYPES: &[(&str, &[&str])] = &[
    (
        "list",
        &[
            "Sequence",
            "MutableSequence",
            "Collection",
            "Iterable",
            "Reversible",
            "Container",
        ],
    ),
    (
        "MutableSequence",
        &[
            "Sequence",
            "Collection",
            "Iterable",
            "Reversible",
            "Container",
        ],
    ),
    (
        "Sequence",
        &["Collection", "Iterable", "Reversible", "Container"],
    ),
    ("dict", &["Mapping", "MutableMapping"]),
    ("MutableMapping", &["Mapping"]),
    (
        "set",
        &[
            "AbstractSet",
            "MutableSet",
            "Collection",
            "Iterable",
            "Container",
        ],
    ),
    (
        "MutableSet",
        &["AbstractSet", "Collection", "Iterable", "Container"],
    ),
    (
        "frozenset",
        &["AbstractSet", "Collection", "Iterable", "Container"],
    ),
    ("AbstractSet", &["Collection", "Iterable", "Container"]),
    ("Collection", &["Iterable", "Container"]),
];

/// The name and the type arguments of a generic written as `Name[args]`, the arguments without
/// spaces, and the name as the standard library spells it: `typing.List` and `List` are `list`.
fn generic(text: &str) -> (String, String) {
    let text = text.trim();
    let (name, args) = match text.split_once('[') {
        Some((name, rest)) => (name, rest.strip_suffix(']').unwrap_or(rest)),
        None => (text, ""),
    };
    let args: String = args.split_whitespace().collect();
    let name = name.trim();
    let name = match name {
        "collections.abc.Set" | "typing.AbstractSet" | "AbstractSet" => "AbstractSet",
        other => {
            let bare = other
                .trim_start_matches("typing_extensions.")
                .trim_start_matches("typing.")
                .trim_start_matches("collections.abc.");
            match bare {
                "List" => "list",
                "Dict" => "dict",
                "Set" => "set",
                "FrozenSet" => "frozenset",
                bare => bare,
            }
        }
    };
    (name.to_string(), args)
}

/// Whether `wide` is `narrow` or a standard collection that `narrow` is a subtype of, with the
/// same type arguments.
fn generalises_one(wide: &str, narrow: &str) -> bool {
    let ((wide_name, wide_args), (narrow_name, narrow_args)) = (generic(wide), generic(narrow));
    wide_args == narrow_args
        && SUBTYPES
            .iter()
            .any(|(sub, supers)| *sub == narrow_name && supers.contains(&wide_name.as_str()))
}

/// Whether every member of `narrow` is a member of `wide` or is generalised by one of its members.
fn generalises(wide: &str, narrow: &str) -> bool {
    let (wide, narrow) = (members(wide), members(narrow));
    !narrow.is_empty()
        && narrow
            .iter()
            .all(|n| wide.iter().any(|w| w == n || generalises_one(w, n)))
}

/// The text with every spelling of one type reduced to one: the standard collections by their
/// normal names, `Optional[T]` as `T | None`, and the members of every union sorted.
fn spelled(text: &str) -> String {
    let mut members: Vec<String> = members(text)
        .iter()
        .flat_map(|member| spelled_member(member))
        .collect();
    members.sort();
    members.dedup();
    members.join("|")
}

/// The members one union member stands for: those of `T` and `None` for `Optional[T]`, otherwise
/// the member with its name and the arguments inside its brackets spelled the same way.
fn spelled_member(member: &str) -> Vec<String> {
    let bare = member.strip_prefix("typing.").unwrap_or(member);
    if let Some(inner) = bare
        .strip_prefix("Optional[")
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return spelled(inner)
            .split('|')
            .map(String::from)
            .chain(std::iter::once("None".to_string()))
            .collect();
    }
    let spelled_name = |name: &str| generic(name).0;
    let spelled_args = |args: &str| {
        Brackets::default()
            .split_top(args, ',')
            .iter()
            .map(|arg| spelled_argument(arg))
            .collect::<Vec<_>>()
            .join(",")
    };
    match member.split_once('[') {
        Some((name, rest)) => vec![format!(
            "{}[{}]",
            spelled_name(name),
            spelled_args(rest.strip_suffix(']').unwrap_or(rest))
        )],
        None => vec![spelled_name(member)],
    }
}

/// A type argument spelled the same way as a member, with a list of arguments such as the
/// parameters of a `Callable` read argument by argument.
fn spelled_argument(argument: &str) -> String {
    match argument
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        Some(inner) => format!(
            "[{}]",
            Brackets::default()
                .split_top(inner, ',')
                .iter()
                .map(|arg| spelled_argument(arg))
                .collect::<Vec<_>>()
                .join(",")
        ),
        None => spelled(argument),
    }
}

/// The members of a union written as `Union[A, B]` or `A | B`, each with its spaces removed. Any
/// other text is a single member.
fn members(text: &str) -> Vec<String> {
    let text = text.trim();
    let inner = text
        .strip_prefix("Union[")
        .and_then(|rest| rest.strip_suffix(']'));
    let parts = match inner {
        Some(inner) => Brackets::default().split_top(inner, ','),
        None => Brackets::default().split_top(text, '|'),
    };
    parts
        .into_iter()
        .map(|part| part.split_whitespace().collect())
        .collect()
}

#[cfg(test)]
#[path = "annotation.test.rs"]
mod tests;
