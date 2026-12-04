//! Java type text: the parts of a printed signature (annotations, parameters, type parameters and
//! modifiers) read as text, and type text read into type references against the declared ids.

use crate::base::convert::type_syntax::ArrayOrigin;
use crate::base::convert::{Names, Scope, TypeSyntax};
use crate::base::html::{Brackets, angle_contents, collapse_whitespace, leading_annotations};
use crate::base::html::{strip_angles, type_parameters};
use crate::model::TypeRef;
use std::collections::BTreeMap;

/// One parameter a signature prints: `@A final T name`, or `T... rest`.
#[derive(Debug, PartialEq)]
pub(crate) struct Parameter {
    /// The parameter name.
    pub(crate) name: String,
    /// The declared type; a variadic `T...` reads as `T[]`.
    pub(crate) ty: String,
    /// The annotations printed before the type.
    pub(crate) annotations: Vec<String>,
    /// Whether the type is written `T...`.
    pub(crate) variadic: bool,
}

impl Parameter {
    /// Whether a `Nullable` annotation marks the parameter.
    pub(crate) fn nullable(&self) -> bool {
        Types::named(&self.annotations, "Nullable")
    }
}

/// Reads Java type text against the ids the input declares and the package they share.
pub(crate) struct Types {
    /// The declared ids, with the package the input analyses.
    names: Names,
}

impl Types {
    /// Angle, round, square and curly brackets nest, and only a double quote opens a literal.
    const BRACKETS: Brackets = Brackets {
        pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')],
        quotes: &['"'],
        arrows: &[],
    };

    /// The primitive types and `void`, which are builtins.
    const PRIMITIVES: &[&str] = &[
        "int", "long", "short", "byte", "char", "boolean", "float", "double", "void",
    ];

    /// The type-text rules of Java: `.` separates names, `[]` is the array suffix and an array
    /// takes the origin of its element, a wildcard reads as its bound, `java` and `jdk` are the
    /// standard library, checked before the declared ids, and a primitive is never nullable.
    const SYNTAX: TypeSyntax = TypeSyntax::new(".")
        .with_array("[]")
        .with_array_origin(ArrayOrigin::Element)
        .with_wildcards(&["? extends ", "? super "])
        .with_builtins_first()
        .with_builtins(Self::PRIMITIVES)
        .with_stdlib(&["java", "jdk"])
        .with_nullable(Self::primitive);

    /// The modifiers Java defines, in the order javadoc prints them.
    const ORDER: &str = "public protected private abstract default static sealed non-sealed final \
        transient volatile synchronized native strictfp";

    /// The reader of the declared ids, with `package` as the package the input analyses.
    pub(crate) fn new(package: &str, ids: impl IntoIterator<Item = String>) -> Self {
        Self {
            names: Names::new(package).with_declared(ids),
        }
    }

    /// The package the input analyses.
    pub(crate) fn package(&self) -> &str {
        self.names.package()
    }

    /// The reference of a type text in `scope`, nullable when an annotation says so.
    pub(crate) fn parse(&self, text: &str, scope: &Scope, nullable: bool) -> TypeRef {
        let parsed = Self::SYNTAX.parse(text, scope, &self.names);
        let nullable = nullable.then_some(true).or(parsed.nullable);
        TypeRef { nullable, ..parsed }
    }

    /// A primitive other than `void` is not nullable; other types are not known to be.
    fn primitive(text: &str) -> Option<bool> {
        (text != "void" && Self::PRIMITIVES.contains(&text)).then_some(false)
    }

    /// A type as the snapshot writes it: whitespace collapsed, and no space after a comma, so
    /// `Map<String, Integer>` reads as `Map<String,Integer>`.
    pub(crate) fn normalize(text: &str) -> String {
        collapse_whitespace(text).replace(", ", ",")
    }

    /// The type with its type arguments and whitespace removed: `Map<K, V>[]` reads as `Map[]`.
    pub(crate) fn erase(text: &str) -> String {
        let stripped = strip_angles(text, Self::BRACKETS);
        stripped.split_whitespace().collect()
    }

    /// The normalized parts of a comma-separated list, split outside brackets and literals.
    pub(crate) fn list(text: &str) -> Vec<String> {
        let parts = Self::BRACKETS.split_trimmed(text, ',', false);
        parts.iter().map(|part| Self::normalize(part)).collect()
    }

    /// The text inside a leading `(` and the `)` that closes it, empty when there is none.
    pub(crate) fn inside(text: &str) -> &str {
        match Self::BRACKETS.matching_close(text, 0) {
            Some(close) if text.starts_with('(') => &text[1..close],
            _ => "",
        }
    }

    /// Whether an annotation whose name, without its arguments, ends in `suffix` is among them.
    pub(crate) fn named(annotations: &[String], suffix: &str) -> bool {
        (annotations.iter()).any(|a| a.split('(').next().unwrap_or("").ends_with(suffix))
    }

    /// The value of one named argument of an annotation, with its quotes removed.
    pub(crate) fn argument(annotation: &str, key: &str) -> Option<String> {
        let start = annotation.find(&format!("{key}="))? + key.len() + 1;
        let rest = &annotation[start..];
        let end = rest.find([',', ')']).unwrap_or(rest.len());
        Some(rest[..end].trim().trim_matches('"').to_string())
    }

    /// The annotations the text starts with, such as `@Deprecated(since = "9")`.
    pub(crate) fn annotations(text: &str) -> Vec<String> {
        leading_annotations(text, &["@"]).0
    }

    /// The parameters of the text inside a signature's parentheses: `@A T name, U... rest`.
    pub(crate) fn parameters(inner: &str) -> Vec<Parameter> {
        let parts = Self::BRACKETS.split_trimmed(inner, ',', false);
        let parameters = parts.iter().filter_map(|part| {
            let (annotations, rest) = leading_annotations(part, &["@"]);
            let rest = rest.strip_prefix("final ").unwrap_or(rest);
            let (ty, name) = rest.rsplit_once(' ')?;
            let ty = Self::normalize(ty);
            Some(Parameter {
                name: name.to_string(),
                variadic: ty.ends_with("..."),
                ty: match ty.strip_suffix("...") {
                    Some(element) => format!("{element}[]"),
                    None => ty,
                },
                annotations,
            })
        });
        parameters.collect()
    }

    /// The type parameters in the first `<...>` of a text, such as `Box<T extends A & B, U>`,
    /// each with its bounds.
    pub(crate) fn type_params(text: &str) -> Vec<(String, Vec<String>)> {
        let params = type_parameters(angle_contents(text).unwrap_or(""), " extends ", '&');
        let normal = |bounds: Vec<String>| bounds.iter().map(|b| Self::normalize(b)).collect();
        params.into_iter().map(|(n, b)| (n, normal(b))).collect()
    }

    /// The modifier words printed, and those implied whose condition holds, once each in javadoc's
    /// order. Words Java does not define come last, in their order, and the keyword naming a
    /// type's kind is left out.
    pub(crate) fn modifiers(printed: &str, implied: &[(&str, bool)]) -> Vec<String> {
        let kinds = ["class", "interface", "enum", "record", "@interface"];
        let printed = printed.split_whitespace().filter(|w| !kinds.contains(w));
        let implied = implied.iter().filter(|(_, on)| *on).map(|(w, _)| *w);
        let words: Vec<&str> = printed.chain(implied).collect();
        let first = |w: &str| words.iter().position(|x| *x == w).unwrap_or(0);
        let rank = |w: &str| match Self::ORDER.split(' ').position(|o| o == w) {
            Some(rank) => (rank, 0),
            None => (usize::MAX, first(w)),
        };
        let ranked: BTreeMap<_, _> = words.iter().map(|w| (rank(w), w.to_string())).collect();
        ranked.into_values().collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
