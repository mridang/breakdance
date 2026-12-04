//! Dart type text read into type references. A name resolves to a declaration of the package by
//! its bare name, else takes the origin the libraries its links name give it, else is a builtin of
//! the SDK or unknown. A function or record type has no origin.

use crate::base::convert::Names;
use crate::base::html::{Brackets, collapse_whitespace};
use crate::model::{Origin, TypeRef};
use std::collections::BTreeMap;

/// Reads type text against the declarations of a package and the libraries its links name.
pub(crate) struct Types {
    /// The ids the package declares, matched by bare name, with the package's name.
    names: Names,
    /// The libraries each type name the pages link is declared in.
    libraries: BTreeMap<String, Vec<String>>,
}

impl Types {
    /// Angle, round, square and curly brackets, with no string literals.
    const BRACKETS: Brackets = Brackets {
        pairs: &[('<', '>'), ('(', ')'), ('[', ']'), ('{', '}')],
        quotes: &[],
        arrows: &[],
    };

    /// The names of the Dart SDK and its common libraries, trusted as builtins.
    const BUILTINS: &'static str = "int double num String bool void dynamic Object Null Never \
        List Map Set Future Stream Iterable Iterator Function Type Enum Record Duration DateTime \
        Uri Comparable Exception Error Symbol BigInt RegExp StackTrace Sink Stopwatch FutureOr \
        StringBuffer Pattern Match Uint8List ByteData ByteBuffer Int32List Uint16List \
        Float64List StreamController StreamSubscription Completer Timer Zone Stdout File \
        Directory FileSystemEntity Process Socket HttpClient Platform Link FormatException \
        ArgumentError StateError UnsupportedError Codec Encoding Converter Utf8Codec JsonCodec \
        AsyncError RangeError UnimplementedError IOException FileMode ProcessResult Stdin \
        InternetAddress Deprecated";

    /// The type reader of a package: the ids it declares, and the libraries of its linked names.
    pub(crate) fn new(
        package: &str,
        ids: impl IntoIterator<Item = String>,
        libraries: BTreeMap<String, Vec<String>>,
    ) -> Self {
        Self {
            names: Names::new(package).with_declared(ids).with_bare_names(),
            libraries,
        }
    }

    /// True for a name of the SDK.
    pub(crate) fn builtin(name: &str) -> bool {
        Self::BUILTINS.split_whitespace().any(|b| b == name)
    }

    /// The reference of a type text. `dynamic` and `Null` are nullable, `void` and `Never` have no
    /// nullability, and any other type is nullable when it ends with `?`.
    pub(crate) fn parse(&self, text: &str) -> TypeRef {
        let text = collapse_whitespace(text);
        let stripped = text.strip_suffix('?').map(str::trim_end);
        let core = stripped.unwrap_or(&text);
        let nullable = match core {
            "dynamic" | "Null" => Some(true),
            "void" | "Never" => None,
            _ => Some(stripped.is_some()),
        };
        let function =
            core.starts_with('(') || core.contains(" Function") || core.starts_with("Function(");
        let (base, args) = match (core.find('<'), core.ends_with('>')) {
            (Some(at), true) if !function => {
                (&core[..at], Self::split(&core[at + 1..core.len() - 1]))
            }
            _ => (core, vec![]),
        };
        let (origin, target) = match function {
            true => (Origin::Unknown, None),
            false => self.origin(base),
        };
        TypeRef {
            origin,
            target,
            args: args.iter().map(|arg| self.parse(arg)).collect(),
            nullable,
            text,
        }
    }

    /// The top-level parts of a type argument list, trimmed. A final part with no text is dropped;
    /// the others are kept even when empty.
    fn split(text: &str) -> Vec<String> {
        let parts = Self::BRACKETS.split_trimmed(text, ',', true);
        match parts.split_last() {
            Some((last, rest)) if last.is_empty() => rest.to_vec(),
            _ => parts,
        }
    }

    /// The origin of a base name, and its target. A declared name is internal. A name linked to
    /// one library is a builtin in `dart:`, internal in the package and external in another
    /// package, where it targets the id its own extraction gives it. Otherwise an SDK name is a
    /// builtin and any other name is unknown.
    fn origin(&self, name: &str) -> (Origin, Option<String>) {
        let own = format!("package:{}/", self.names.package());
        let linked = match self.libraries.get(name).map(Vec::as_slice) {
            Some([lib]) if lib.starts_with("dart:") => Some((Origin::Builtin, None)),
            Some([lib]) if lib.starts_with(&own) => Some((Origin::Internal, None)),
            Some([lib]) if lib.starts_with("package:") => {
                Some((Origin::External, Some(format!("{lib}#{name}"))))
            }
            _ => None,
        };
        match self.names.declared_id(name, "#") {
            Some(id) => (Origin::Internal, Some(id)),
            None => linked.unwrap_or(match Self::builtin(name) {
                true => (Origin::Builtin, None),
                false => (Origin::Unknown, None),
            }),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
