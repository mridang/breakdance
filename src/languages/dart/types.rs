//! Reads a type from its text and resolves its origin and target from the names the package
//! declares and references. Also marks the type parameters in scope, so a name a symbol's owner
//! binds is not read as a type.

use super::builtins::BUILTINS;
use super::model::Package;
use super::node::collapse;
use crate::model::{Origin, Symbol, TypeRef};
use std::collections::BTreeMap;

/// What the converter knows about the names of the package.
pub(crate) struct Names {
    /// The package being converted.
    package: String,
    /// The id prefix of the entry library, `package:<pkg>/<entry>`.
    prefix: String,
    /// Declared name to the id it resolves to.
    names: BTreeMap<String, String>,
    /// Every type the public API names, with the libraries that declare a type of that name.
    libs: BTreeMap<String, Vec<String>>,
}

impl Names {
    /// The names of a package: each declaration's id, and each stub's id in the library declaring
    /// it. A name declared twice keeps its first id.
    pub(crate) fn new(pkg: &Package) -> Self {
        let prefix = pkg.prefix();
        let declared = [
            &pkg.classes,
            &pkg.mixins,
            &pkg.enums,
            &pkg.extensions,
            &pkg.extension_types,
            &pkg.typedefs,
        ]
        .into_iter()
        .flatten()
        .map(|e| (e.name.clone(), format!("{prefix}#{}", e.name)));
        let stubs = pkg
            .hidden
            .iter()
            .map(|s| (s.name.clone(), format!("{}#{}", s.declared_in, s.name)));
        let names = declared
            .chain(stubs)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        Self {
            package: pkg.name.clone(),
            prefix,
            names,
            libs: pkg.referenced.clone(),
        }
    }

    /// The id of a top-level declaration named `name` in the entry library.
    pub(crate) fn top_id(&self, name: &str) -> String {
        format!("{}#{}", self.prefix, name)
    }

    /// Reads a type from its text. An external type takes its own id as its target, the id its
    /// own extraction would name it.
    pub(crate) fn type_ref(&self, text: &str, nullable: Option<bool>) -> TypeRef {
        let text = collapse(text);
        let (base, q) = match text.strip_suffix('?') {
            Some(x) => (x.trim_end().to_string(), true),
            None => (text.clone(), false),
        };
        let nullable = nullable.or(match base.as_str() {
            "dynamic" | "Null" => Some(true),
            "void" | "Never" => None,
            _ => Some(q),
        });
        let is_function =
            base.starts_with('(') || base.contains(" Function") || base.starts_with("Function(");
        if is_function {
            return TypeRef {
                text,
                origin: Origin::Unknown,
                target: None,
                args: vec![],
                nullable,
            };
        }
        let (name, args) = match (base.find('<'), base.ends_with('>')) {
            (Some(i), true) => (&base[..i], split_top(&base[i + 1..base.len() - 1])),
            _ => (base.as_str(), vec![]),
        };
        let (origin, target) = if let Some(id) = self.names.get(name) {
            (Origin::Internal, Some(id.clone()))
        } else if let Some(libs) = self.libs.get(name)
            && let Some(origin) = origin_of(libs, &self.package)
        {
            let target = (origin == Origin::External).then(|| format!("{}#{}", libs[0], name));
            (origin, target)
        } else if BUILTINS.contains(&name) {
            (Origin::Builtin, None)
        } else {
            (Origin::Unknown, None)
        };
        TypeRef {
            text,
            origin,
            target,
            args: args.iter().map(|a| self.type_ref(a, None)).collect(),
            nullable,
        }
    }
}

/// Origin of a type from the libraries that declare it: `dart:` is a builtin, the package's own
/// libraries are internal, any other package is a dependency. A name declared by more than one
/// library is not classified.
fn origin_of(libs: &[String], package: &str) -> Option<Origin> {
    let [lib] = libs else { return None };
    if lib.starts_with("dart:") {
        Some(Origin::Builtin)
    } else if lib.starts_with(&format!("package:{package}/")) {
        Some(Origin::Internal)
    } else if lib.starts_with("package:") {
        Some(Origin::External)
    } else {
        None
    }
}

/// The comma-separated parts of a type argument list, at the top level of its brackets. An empty
/// part before a comma is kept; a trailing blank part is not.
fn split_top(inner: &str) -> Vec<String> {
    let depths = inner.char_indices().scan(0i32, |depth, (i, c)| {
        match c {
            '<' | '(' | '{' | '[' => *depth += 1,
            '>' | ')' | '}' | ']' => *depth -= 1,
            _ => {}
        }
        Some((i, c, *depth))
    });
    let cuts: Vec<usize> = depths
        .filter(|(_, c, depth)| *c == ',' && *depth == 0)
        .map(|(i, _, _)| i)
        .collect();
    let starts = std::iter::once(0).chain(cuts.iter().map(|i| i + 1));
    let ends = cuts.iter().copied().chain(std::iter::once(inner.len()));
    let parts: Vec<&str> = starts.zip(ends).map(|(s, e)| &inner[s..e]).collect();
    let count = parts.len();
    parts
        .into_iter()
        .enumerate()
        .filter_map(|(k, part)| {
            let t = part.trim();
            (k + 1 < count || !t.is_empty()).then(|| t.to_string())
        })
        .collect()
}

/// Marks each reference to a type parameter in scope (the `T` of `Future<T>`) as
/// [`Origin::TypeParam`] with no target, recursing into the arguments.
fn mark_type_params(t: TypeRef, scope: &[String]) -> TypeRef {
    let base = t.text.trim_end_matches('?').trim_end();
    let in_scope = t.args.is_empty() && scope.iter().any(|p| p == base);
    let args = t
        .args
        .into_iter()
        .map(|a| mark_type_params(a, scope))
        .collect();
    TypeRef {
        origin: if in_scope {
            Origin::TypeParam
        } else {
            t.origin
        },
        target: if in_scope { None } else { t.target },
        args,
        ..t
    }
}

/// Marks the type parameters in scope in one symbol. A symbol's own type parameters are in scope,
/// and so are its owner's.
fn scope_symbol(sym: Symbol, declared: &BTreeMap<String, Vec<String>>) -> Symbol {
    let own = sym.type_params.iter().map(|p| p.name.clone());
    let outer = sym
        .parent
        .as_ref()
        .and_then(|p| declared.get(p))
        .into_iter()
        .flatten()
        .cloned();
    let scope: Vec<String> = own.chain(outer).collect();
    if scope.is_empty() {
        return sym;
    }
    let mark = |t: TypeRef| mark_type_params(t, &scope);
    Symbol {
        ty: sym.ty.map(mark),
        signature: sym.signature.map(|sig| crate::model::Signature {
            params: sig
                .params
                .into_iter()
                .map(|p| crate::model::Param {
                    ty: p.ty.map(mark),
                    ..p
                })
                .collect(),
            returns: sig.returns.map(mark),
            throws: sig.throws.into_iter().map(mark).collect(),
        }),
        supertypes: sym
            .supertypes
            .into_iter()
            .map(|s| crate::model::Supertype {
                ty: mark(s.ty),
                ..s
            })
            .collect(),
        type_params: sym
            .type_params
            .into_iter()
            .map(|tp| crate::model::TypeParam {
                bounds: tp.bounds.into_iter().map(mark).collect(),
                default: tp.default.map(mark),
                ..tp
            })
            .collect(),
        ..sym
    }
}

/// Marks the type parameters in scope across every symbol. Runs after all symbols exist, so that
/// an owner's parameters are known: a type parameter is in scope in its owner and in every member
/// of that owner, so a method sees both its own parameters and its class's.
pub(crate) fn mark_scoped(syms: Vec<Symbol>) -> Vec<Symbol> {
    let declared: BTreeMap<String, Vec<String>> = syms
        .iter()
        .map(|s| {
            (
                s.id.clone(),
                s.type_params.iter().map(|p| p.name.clone()).collect(),
            )
        })
        .collect();
    syms.into_iter()
        .map(|sym| scope_symbol(sym, &declared))
        .collect()
}
