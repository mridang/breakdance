//! Reading the text of a javadoc signature: type text, annotations, parameter lists, type
//! parameters, supertypes and modifiers. Everything here works on strings; the page readers find
//! the text and hand it over.

use super::model::{MemberKind, Modifier, Parameter, TypeKind, TypeParameter};
use crate::base::html::collapse_whitespace;
use std::collections::BTreeMap;
use std::iter::once;
use std::ops::ControlFlow::{Break, Continue};

/// A type as the snapshot writes it: whitespace collapsed, and no space after a comma inside
/// `<...>`, so `Map<String, Integer>` reads as `Map<String,Integer>`.
pub(crate) fn normalize(text: &str) -> String {
    collapse_whitespace(text).replace(", ", ",")
}

/// Splits the text at `sep` where it is outside `<>`, `()`, `[]`, `{}` and string literals. Each
/// part is trimmed, and empty parts are dropped.
pub(crate) fn split_outside(text: &str, sep: char) -> Vec<String> {
    let (head, tail) = match top_level(text, sep) {
        Some(at) => (&text[..at], Some(&text[at + sep.len_utf8()..])),
        None => (text, None),
    };
    once(head.trim().to_string())
        .chain(
            tail.map(|rest| split_outside(rest, sep))
                .unwrap_or_default(),
        )
        .filter(|part| !part.is_empty())
        .collect()
}

/// The byte offset of the first `sep` outside brackets and string literals.
fn top_level(text: &str, sep: char) -> Option<usize> {
    let scan = text
        .char_indices()
        .try_fold((0i32, false), |(depth, quoted), (at, c)| match c {
            '"' => Continue((depth, !quoted)),
            _ if quoted => Continue((depth, quoted)),
            '<' | '(' | '[' | '{' => Continue((depth + 1, quoted)),
            '>' | ')' | ']' | '}' => Continue((depth - 1, quoted)),
            c if c == sep && depth == 0 => Break(at),
            _ => Continue((depth, quoted)),
        });
    match scan {
        Break(at) => Some(at),
        Continue(_) => None,
    }
}

/// The text between a leading `(` and the `)` that closes it.
pub(crate) fn parenthesised(text: &str) -> Option<&str> {
    let scan = text
        .char_indices()
        .try_fold(0i32, |depth, (at, c)| match c {
            '(' => Continue(depth + 1),
            ')' if depth == 1 => Break(at),
            ')' => Continue(depth - 1),
            _ => Continue(depth),
        });
    match scan {
        Break(at) => Some(&text[1..at]),
        Continue(_) => None,
    }
}

/// The annotations the text starts with, such as `@Deprecated(since = "9")`, and the text after
/// them.
pub(crate) fn take_annotations(text: &str) -> (Vec<String>, &str) {
    if !text.starts_with('@') {
        return (Vec::new(), text);
    }
    let end = annotation_end(text);
    let (more, rest) = take_annotations(text[end..].trim_start());
    (once(text[..end].to_string()).chain(more).collect(), rest)
}

/// The end of the annotation that starts the text: its dotted name, then its argument list when
/// one follows. Parentheses inside string arguments do not count.
fn annotation_end(text: &str) -> usize {
    let name_end = text
        .char_indices()
        .skip(1)
        .find(|(_, c)| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '$')))
        .map_or(text.len(), |(at, _)| at);
    if !text[name_end..].starts_with('(') {
        return name_end;
    }
    let scan = text[name_end..].char_indices().try_fold(
        (0i32, false, false),
        |(depth, quoted, escaped), (at, c)| match (quoted, c) {
            _ if escaped => Continue((depth, quoted, false)),
            (true, '\\') => Continue((depth, true, true)),
            (true, '"') => Continue((depth, false, false)),
            (true, _) => Continue((depth, true, false)),
            (false, '"') => Continue((depth, true, false)),
            (false, '(') => Continue((depth + 1, false, false)),
            (false, ')') if depth == 1 => Break(name_end + at + 1),
            (false, ')') => Continue((depth - 1, false, false)),
            _ => Continue((depth, false, false)),
        },
    );
    match scan {
        Break(end) => end,
        Continue(_) => text.len(),
    }
}

/// The parameters of the text inside a signature's parentheses (`@A T name, U... rest`), and
/// whether one of them is variadic. A variadic `U...` reads as the array type `U[]`.
pub(crate) fn parameters(inner: &str) -> (Vec<Parameter>, bool) {
    let parsed: Vec<(Parameter, bool)> = split_outside(inner, ',')
        .iter()
        .filter_map(|part| {
            let (annotations, rest) = take_annotations(part);
            let rest = rest.strip_prefix("final ").unwrap_or(rest);
            let (ty, name) = rest.rsplit_once(' ')?;
            let ty = normalize(ty);
            let variadic = ty.ends_with("...");
            let ty = match ty.strip_suffix("...") {
                Some(element) => format!("{element}[]"),
                None => ty.clone(),
            };
            let parameter = Parameter {
                name: name.to_string(),
                ty,
                annotations,
            };
            Some((parameter, variadic))
        })
        .collect();
    let variadic = parsed.iter().any(|(_, variadic)| *variadic);
    (parsed.into_iter().map(|(p, _)| p).collect(), variadic)
}

/// The type parameters in the first `<...>` of a declared name, such as `Shapes<T extends X>`.
pub(crate) fn type_parameters_of_name(name: &str) -> Vec<TypeParameter> {
    match (name.find('<'), name.rfind('>')) {
        (Some(open), Some(close)) if close > open => type_parameters(&name[open + 1..close]),
        _ => Vec::new(),
    }
}

/// The type parameters of the text inside the angle brackets: `T extends A & B, U`.
pub(crate) fn type_parameters(inner: &str) -> Vec<TypeParameter> {
    split_outside(inner, ',')
        .into_iter()
        .map(|part| match part.split_once(" extends ") {
            Some((name, bounds)) => TypeParameter {
                name: name.trim().to_string(),
                bounds: split_outside(bounds, '&')
                    .iter()
                    .map(|b| normalize(b))
                    .collect(),
            },
            None => TypeParameter {
                name: part,
                bounds: Vec::new(),
            },
        })
        .collect()
}

/// The supertypes a class page prints after the name, with the implicit ones javadoc leaves out
/// filled in as the snapshot spells them.
pub(crate) struct Heritage {
    /// The superclass; `java.lang.Object`, `Enum<T>` or `Record` when implicit.
    pub(crate) superclass: Option<String>,
    /// The implemented interfaces, or the extended ones for an interface.
    pub(crate) interfaces: Vec<String>,
    /// The subtypes after `permits`.
    pub(crate) permits: Vec<String>,
}

impl Heritage {
    /// Reads the `extends`, `implements` and `permits` text of a type of `kind` named
    /// `qualified_name`.
    pub(crate) fn read(text: &str, kind: TypeKind, qualified_name: &str) -> Self {
        let (body, permits) = match text.split_once(" permits ") {
            Some((body, permits)) => (body, split_outside(permits, ',')),
            None => (text, Vec::new()),
        };
        let body = body.trim();
        let (extends, implements) = match body.strip_prefix("extends ") {
            Some(rest) => rest.split_once(" implements ").unwrap_or((rest, "")),
            None => ("", body.strip_prefix("implements ").unwrap_or("")),
        };
        let types = |list: &str| -> Vec<String> {
            split_outside(list, ',')
                .iter()
                .map(|t| normalize(t))
                .collect()
        };
        let extends = types(extends);
        let implements = types(implements);
        let permits = permits.iter().map(|t| normalize(t)).collect();
        let (superclass, interfaces) = match kind {
            TypeKind::Interface => (None, extends),
            TypeKind::AnnotationType => (None, vec!["java.lang.annotation.Annotation".into()]),
            TypeKind::Enum => (
                Some(format!("java.lang.Enum<{qualified_name}>")),
                implements,
            ),
            TypeKind::Record => (Some("java.lang.Record".into()), implements),
            TypeKind::Class => (
                Some(
                    extends
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "java.lang.Object".into()),
                ),
                implements,
            ),
        };
        Self {
            superclass,
            interfaces,
            permits,
        }
    }
}

/// The modifiers of a type: the words its signature prints, without the keyword naming its kind,
/// plus the implicit ones. An interface or annotation is `abstract`, a record `final`, and a
/// nested type that is not a class `static`.
pub(crate) fn type_modifiers(text: &str, kind: TypeKind, nested: bool) -> Vec<Modifier> {
    let printed = text
        .split_whitespace()
        .filter(|w| !matches!(*w, "class" | "interface" | "enum" | "record" | "@interface"))
        .map(Modifier::from_word)
        .collect();
    let by_kind = match kind {
        TypeKind::Interface | TypeKind::AnnotationType => vec![Modifier::Abstract],
        TypeKind::Record => vec![Modifier::Final],
        TypeKind::Class | TypeKind::Enum => Vec::new(),
    };
    let by_nesting = match nested && kind != TypeKind::Class {
        true => vec![Modifier::Static],
        false => Vec::new(),
    };
    in_printed_order(with_missing(printed, by_kind.into_iter().chain(by_nesting)))
}

/// The modifiers of a member: the words its signature prints, plus the implicit ones. An
/// interface's methods are `public` unless private or protected, and `abstract` unless default,
/// static or private; its fields and every enum constant are `public static final`.
pub(crate) fn member_modifiers(text: &str, kind: MemberKind, interface: bool) -> Vec<Modifier> {
    let printed: Vec<Modifier> = text.split_whitespace().map(Modifier::from_word).collect();
    let has = |wanted: &[Modifier]| printed.iter().any(|m| wanted.contains(m));
    let implicit = match kind {
        MemberKind::Method if interface => {
            let public =
                (!has(&[Modifier::Private, Modifier::Protected])).then_some(Modifier::Public);
            let abstract_ = (!has(&[Modifier::Default, Modifier::Static, Modifier::Private]))
                .then_some(Modifier::Abstract);
            public.into_iter().chain(abstract_).collect()
        }
        MemberKind::Field if interface => vec![Modifier::Public, Modifier::Static, Modifier::Final],
        MemberKind::EnumConstant => vec![Modifier::Public, Modifier::Static, Modifier::Final],
        _ => Vec::new(),
    };
    in_printed_order(with_missing(printed, implicit))
}

/// The modifiers with each implicit one that is not printed appended.
fn with_missing(
    printed: Vec<Modifier>,
    implicit: impl IntoIterator<Item = Modifier>,
) -> Vec<Modifier> {
    let missing: Vec<Modifier> = implicit
        .into_iter()
        .filter(|m| !printed.contains(m))
        .collect();
    printed.into_iter().chain(missing).collect()
}

/// The modifiers in the order javadoc prints them, without repeats. Words Java does not define
/// keep their relative order at the end.
fn in_printed_order(modifiers: Vec<Modifier>) -> Vec<Modifier> {
    let ranked: BTreeMap<(usize, usize), Modifier> = modifiers
        .into_iter()
        .enumerate()
        .map(|(at, m)| ((m.rank(), at), m))
        .collect();
    let sorted: Vec<Modifier> = ranked.into_values().collect();
    sorted
        .iter()
        .enumerate()
        .filter(|(at, m)| *at == 0 || sorted[at - 1] != **m)
        .map(|(_, m)| m.clone())
        .collect()
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
