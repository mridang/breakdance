//! Converts a Go dump into a model snapshot: packages, named types with their fields and methods,
//! functions, and constants or variables, each with its type references, signature and `ext`
//! entries.

use super::ext::{self, Ext};
use super::model::{
    Dump, FieldSpec, FuncSpec, NamedSpec, PackageSpec, SignatureSpec, TypeSpec, ValueSpec,
};
use super::signature::{PREDECLARED, SQUARE, element_head, recv_tparams, split_top, strip_recv};
use crate::model::*;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

/// The symbols and the unresolved notes one declaration produces, in output order.
type Converted = (Vec<Symbol>, Vec<Unresolved>);

/// What the conversion carries down a dump: the module path, the known type names and the type
/// parameters in scope.
#[derive(Clone)]
struct ConvertContext<'a> {
    /// The module path the dump belongs to.
    module: &'a str,
    /// The qualified names of every type on the pages.
    known: &'a BTreeSet<String>,
    /// The type parameters in scope.
    tparams: Vec<String>,
}

impl<'a> ConvertContext<'a> {
    /// This context with the given type parameter names in scope.
    fn with_tparams(&self, names: Vec<String>) -> ConvertContext<'a> {
        ConvertContext {
            tparams: names,
            ..self.clone()
        }
    }
}

/// Converts an extractor dump into a snapshot. The tool name and the unresolved notes from reading
/// the input are recorded with the notes the conversion adds.
pub fn snapshot_from_dump(
    dump: Dump,
    tool: &str,
    unresolved: Vec<Unresolved>,
) -> anyhow::Result<Snapshot> {
    let paths: Vec<&str> = dump
        .packages
        .iter()
        .map(|p| p.import_path.as_str())
        .collect();
    let inferred = infer_module(&paths);
    let module = if dump.module.is_empty() {
        inferred.clone()
    } else {
        dump.module.clone()
    };
    let notes: Vec<Unresolved> = if dump.module.is_empty() && !inferred.is_empty() {
        vec![Unresolved {
            symbol: None,
            reason: format!("module path not in input; inferred `{inferred}` from import paths"),
        }]
    } else {
        vec![]
    };
    let known: BTreeSet<String> = dump
        .packages
        .iter()
        .flat_map(|p| {
            p.types
                .iter()
                .map(move |t| format!("{}.{}", p.import_path, t.name))
        })
        .collect();
    let cx = ConvertContext {
        module: &module,
        known: &known,
        tparams: vec![],
    };
    let (symbols, unresolved_out): (Vec<Vec<Symbol>>, Vec<Vec<Unresolved>>) = dump
        .packages
        .iter()
        .map(|p| adapt_package(&cx, &dump, p))
        .unzip();
    let symbols: Vec<Symbol> = symbols.into_iter().flatten().collect();
    let symbols = sorted(symbols, |s| s.id.clone());
    let unresolved_all: Vec<Unresolved> = unresolved
        .into_iter()
        .chain(unresolved_out.into_iter().flatten())
        .chain(notes)
        .collect();
    let unresolved = sorted(unresolved_all, |u| (u.symbol.clone(), u.reason.clone()));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "go".into(),
        package: module,
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}

/// The items sorted by their key. Items with equal keys keep their input order.
fn sorted<T, K: Ord>(items: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| ((key(&item), i), item))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

/// Infers a module path from import paths: their longest common path prefix, trimmed to the module
/// root. Empty when there are no paths.
fn infer_module(paths: &[&str]) -> String {
    let Some(first) = paths.first() else {
        return String::new();
    };
    let common = paths[1..]
        .iter()
        .fold(first.split('/').collect::<Vec<&str>>(), |common, p| {
            let n = common
                .iter()
                .zip(p.split('/'))
                .take_while(|(a, b)| **a == *b)
                .count();
            common[..n].to_vec()
        });
    let common = if common.first().is_some_and(|h| h.contains('.')) && common.len() > 3 {
        let n = if is_version(common[3]) { 4 } else { 3 };
        common[..n].to_vec()
    } else {
        common
    };
    common.join("/")
}

/// Whether a path segment is a major version such as `v2`.
fn is_version(s: &str) -> bool {
    s.len() > 1 && s.starts_with('v') && s[1..].bytes().all(|b| b.is_ascii_digit())
}

/// Converts one package: its package symbol, then its types, functions and values.
fn adapt_package(cx: &ConvertContext<'_>, dump: &Dump, p: &PackageSpec) -> Converted {
    let pid = p.import_path.clone();
    let package = Symbol {
        visibility: vis(&p.visibility),
        ext: ext::merged([
            ext::text("goos", &dump.goos),
            ext::text("goarch", &dump.goarch),
            ext::text("tags", &dump.tags),
            ext::kept("visibility", &p.visibility),
        ]),
        ..base(&pid, Kind::Package, &p.name, None, &p.doc, "")
    };
    let types = concat(p.types.iter().map(|t| adapt_type(cx, &pid, t)).collect());
    let funcs: Vec<Symbol> = p
        .funcs
        .iter()
        .map(|f| adapt_function(cx, &pid, f))
        .collect();
    let values = concat(p.values.iter().map(|v| adapt_value(cx, &pid, v)).collect());
    (
        once(package)
            .chain(types.0)
            .chain(funcs)
            .chain(values.0)
            .collect(),
        types.1.into_iter().chain(values.1).collect(),
    )
}

/// Joins several conversions into one, keeping their order.
fn concat(parts: Vec<Converted>) -> Converted {
    let (symbols, unresolved): (Vec<Vec<Symbol>>, Vec<Vec<Unresolved>>) = parts.into_iter().unzip();
    (
        symbols.into_iter().flatten().collect(),
        unresolved.into_iter().flatten().collect(),
    )
}

/// Maps a dump visibility word to a model visibility, defaulting to public.
fn vis(v: &str) -> Visibility {
    match v {
        "private" => Visibility::Private,
        "internal" => Visibility::Internal,
        _ => Visibility::Public,
    }
}

/// A symbol with its identity, parent, documentation and deprecation filled in. The visibility is
/// public until the caller sets it.
fn base(id: &str, kind: Kind, name: &str, parent: Option<&str>, doc: &str, dep: &str) -> Symbol {
    let message = if dep.is_empty() {
        deprecated_from_doc(doc)
    } else {
        Some(dep.to_string())
    };
    Symbol {
        parent: parent.map(String::from),
        visibility: Visibility::Public,
        docs: (!doc.trim().is_empty()).then(|| doc.trim_end().to_string()),
        deprecated: message.map(|m| Deprecation {
            message: (!m.is_empty()).then_some(m),
            since: None,
            for_removal: false,
        }),
        ..Symbol::new(id, kind, name)
    }
}

/// The text of a `Deprecated:` paragraph in the docstring, without its label.
fn deprecated_from_doc(doc: &str) -> Option<String> {
    doc.split("\n\n")
        .map(str::trim)
        .find_map(|p| p.strip_prefix("Deprecated:").map(|r| r.trim().to_string()))
}

/// The names of the type parameters, in declaration order.
fn tparam_names(params: &[NamedSpec]) -> Vec<String> {
    params.iter().map(|p| p.name.clone()).collect()
}

/// Converts dump type parameters into model type parameters with their bounds.
fn type_params(cx: &ConvertContext<'_>, ps: &[NamedSpec]) -> Vec<TypeParam> {
    ps.iter()
        .map(|p| TypeParam {
            name: p.name.clone(),
            bounds: split_top(&p.ty, '|')
                .iter()
                .map(|b| type_ref(cx, b))
                .collect(),
            variance: None,
            default: None,
        })
        .collect()
}

/// Converts a named type into a type symbol, followed by its fields and its methods.
fn adapt_type(cx: &ConvertContext<'_>, pid: &str, t: &TypeSpec) -> Converted {
    let tid = format!("{pid}.{}", t.name);
    let (kind, unresolved) = match t.kind.as_str() {
        "struct" => (Kind::Struct, vec![]),
        "interface" => (Kind::Interface, vec![]),
        "alias" | "defined" => (Kind::TypeAlias, vec![]),
        other => (
            Kind::Other,
            vec![Unresolved {
                symbol: Some(tid.clone()),
                reason: format!("unknown type kind `{other}`"),
            }],
        ),
    };
    let tcx = cx.with_tparams(tparam_names(&t.type_params));
    let (modifiers, ty) = match t.kind.as_str() {
        "alias" => (vec!["alias".into()], Some(type_ref(&tcx, &t.alias_of))),
        "defined" => (vec!["defined".into()], Some(type_ref(&tcx, &t.underlying))),
        _ => (vec![], None),
    };
    let supertypes: Vec<Supertype> = t
        .embeds
        .iter()
        .map(|e| embeds(&tcx, e))
        .chain(
            t.fields
                .iter()
                .filter(|f| f.embedded)
                .map(|f| embeds(&tcx, &f.ty)),
        )
        .collect();
    let symbol = Symbol {
        visibility: vis(&t.visibility),
        modifiers,
        supertypes,
        ty,
        type_params: type_params(&tcx, &t.type_params),
        ext: ext::merged([
            ext::kept("kind", &t.kind),
            ext::kept("visibility", &t.visibility),
        ]),
        ..base(&tid, kind, &t.name, Some(pid), &t.doc, &t.deprecated)
    };
    let fields = adapt_fields(&tcx, &tid, t);
    let methods = adapt_methods(cx, &tid, t);
    (
        once(symbol).chain(fields).chain(methods).collect(),
        unresolved,
    )
}

/// The supertype relation of an embedded type.
fn embeds(cx: &ConvertContext<'_>, text: &str) -> Supertype {
    Supertype {
        relation: "embeds".into(),
        ty: type_ref(cx, text),
    }
}

/// One field symbol for each struct field of the type.
fn adapt_fields(cx: &ConvertContext<'_>, tid: &str, t: &TypeSpec) -> Vec<Symbol> {
    t.fields.iter().map(|f| adapt_field(cx, tid, f)).collect()
}

/// One field symbol, with its type, tag and whether it is embedded.
fn adapt_field(cx: &ConvertContext<'_>, tid: &str, f: &FieldSpec) -> Symbol {
    Symbol {
        visibility: vis(&f.visibility),
        ty: Some(type_ref(cx, &f.ty)),
        ext: ext::merged([
            ext::kept("visibility", &f.visibility),
            ext::kept("tag", &f.tag),
            ext::flag_if(f.embedded, "embedded"),
        ]),
        ..base(
            &format!("{tid}.{}", f.name),
            Kind::Field,
            &f.name,
            Some(tid),
            "",
            "",
        )
    }
}

/// The interface methods, then the concrete methods, of a type.
fn adapt_methods(cx: &ConvertContext<'_>, tid: &str, t: &TypeSpec) -> Vec<Symbol> {
    let owner_tparams = tparam_names(&t.type_params);
    let interface = t.interface_methods.iter().map(|m| {
        method(
            cx,
            tid,
            m,
            false,
            &owner_tparams,
            ext::flag_if(true, "interfaceMethod"),
        )
    });
    let concrete = t.methods.iter().map(|m| {
        let promoted = strip_recv(&m.recv) != tid;
        method(
            cx,
            tid,
            m,
            true,
            &owner_tparams,
            ext::flag_if(promoted, "promoted"),
        )
    });
    interface.chain(concrete).collect()
}

/// One method symbol. A concrete method records its receiver and whether the receiver is a pointer;
/// `extra` holds the flags the caller adds.
fn method(
    cx: &ConvertContext<'_>,
    owner: &str,
    m: &FuncSpec,
    concrete: bool,
    owner_tparams: &[String],
    extra: Ext,
) -> Symbol {
    let names = recv_tparams(&m.recv).unwrap_or_else(|| owner_tparams.to_vec());
    let receiver = if concrete {
        merged_receiver(m)
    } else {
        Ext::new()
    };
    let pointer_receiver = concrete && m.ptr_recv;
    Symbol {
        visibility: vis(&m.visibility),
        modifiers: if pointer_receiver {
            vec!["pointer-receiver".into()]
        } else {
            vec![]
        },
        signature: Some(fill_signature(&cx.with_tparams(names), &m.sig)),
        ext: ext::merged([
            ext::kept("visibility", &m.visibility),
            ext::kept("recv", &m.recv),
            receiver,
            ext::signature(&m.sig),
            extra,
        ]),
        ..base(
            &format!("{owner}.{}", m.name),
            Kind::Method,
            &m.name,
            Some(owner),
            &m.doc,
            &m.deprecated,
        )
    }
}

/// The receiver entries of a concrete method: its receiver text and whether it is a pointer.
fn merged_receiver(m: &FuncSpec) -> Ext {
    ext::merged([
        ext::text("receiver", &m.recv),
        ext::flag_if(m.ptr_recv, "ptrRecv"),
    ])
}

/// One function symbol, with its type parameters and signature.
fn adapt_function(cx: &ConvertContext<'_>, pid: &str, f: &FuncSpec) -> Symbol {
    let fcx = cx.with_tparams(tparam_names(&f.sig.type_params));
    Symbol {
        visibility: vis(&f.visibility),
        type_params: type_params(&fcx, &f.sig.type_params),
        signature: Some(fill_signature(&fcx, &f.sig)),
        ext: ext::merged([
            ext::kept("visibility", &f.visibility),
            ext::signature(&f.sig),
        ]),
        ..base(
            &format!("{pid}.{}", f.name),
            Kind::Function,
            &f.name,
            Some(pid),
            &f.doc,
            &f.deprecated,
        )
    }
}

/// One constant or variable symbol. A block kind that is neither reports an unresolved note and
/// reads as a variable.
fn adapt_value(cx: &ConvertContext<'_>, pid: &str, v: &ValueSpec) -> Converted {
    let id = format!("{pid}.{}", v.name);
    let (kind, unresolved) = match v.kind.as_str() {
        "const" => (Kind::Constant, vec![]),
        "var" => (Kind::Variable, vec![]),
        other => (
            Kind::Variable,
            vec![Unresolved {
                symbol: Some(id.clone()),
                reason: format!("unknown value kind `{other}`"),
            }],
        ),
    };
    let symbol = Symbol {
        visibility: vis(&v.visibility),
        ty: Some(type_ref(cx, &v.ty)),
        value: (!v.value.is_empty()).then(|| v.value.clone()),
        ext: ext::merged([
            ext::kept("kind", &v.kind),
            ext::kept("visibility", &v.visibility),
        ]),
        ..base(&id, kind, &v.name, Some(pid), &v.doc, &v.deprecated)
    };
    (vec![symbol], unresolved)
}

/// The signature of a function or method: its parameters, its results and the variadic marker.
fn fill_signature(cx: &ConvertContext<'_>, sig: &SignatureSpec) -> Signature {
    let n = sig.params.len();
    let params = sig
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let variadic = sig.variadic && i + 1 == n;
            let text = if variadic {
                p.ty.strip_prefix("[]").unwrap_or(&p.ty)
            } else {
                &p.ty
            };
            Param {
                name: if p.name.is_empty() {
                    "_".into()
                } else {
                    p.name.clone()
                },
                kind: if variadic {
                    ParamKind::Variadic
                } else {
                    ParamKind::Positional
                },
                ty: Some(type_ref(cx, text)),
                optional: variadic,
                default: None,
            }
        })
        .collect();
    let returns = match sig.results.as_slice() {
        [] => None,
        [only] => Some(type_ref(cx, &only.ty)),
        many => Some(TypeRef {
            text: format!(
                "({})",
                many.iter()
                    .map(|r| r.ty.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            origin: Origin::Unknown,
            target: None,
            args: many.iter().map(|r| type_ref(cx, &r.ty)).collect(),
            nullable: None,
        }),
    };
    Signature {
        params,
        returns,
        throws: vec![],
    }
}

/// Reads Go type text into a model type reference, with its origin, its resolved target and its
/// generic arguments.
fn type_ref(cx: &ConvertContext<'_>, text: &str) -> TypeRef {
    let text = text.trim();
    let plain = TypeRef {
        nullable: text.starts_with('*').then_some(true),
        ..TypeRef::text(text)
    };
    match text.strip_prefix("untyped ") {
        Some(rest) if !rest.is_empty() => TypeRef {
            origin: Origin::Builtin,
            ..plain
        },
        Some(_) => plain,
        None => named_type(cx, text, plain),
    }
}

/// The reference for a type text that names something, classified and with its arguments read.
fn named_type(cx: &ConvertContext<'_>, text: &str, plain: TypeRef) -> TypeRef {
    let Some(head) = element_head(text) else {
        return plain;
    };
    let end = head
        .find(|c: char| !(c.is_alphanumeric() || "_./-~".contains(c)))
        .unwrap_or(head.len());
    let (run, rest) = head.split_at(end);
    if run.is_empty() || matches!(run, "func" | "struct" | "interface") {
        return plain;
    }
    if cx.tparams.iter().any(|p| p == run) {
        return TypeRef {
            origin: Origin::TypeParam,
            ..plain
        };
    }
    let classified = classify(cx, run, plain);
    let args = match rest.strip_prefix('[') {
        Some(inner) if SQUARE.matching_close(rest, 0) == Some(rest.len() - 1) => {
            split_top(&inner[..inner.len() - 1], ',')
                .iter()
                .map(|a| type_ref(cx, a))
                .collect()
        }
        _ => vec![],
    };
    TypeRef { args, ..classified }
}

/// Decides where a referenced type comes from: this module, an external module, the standard
/// library or the predeclared set. A type of this module links to its symbol when the module has
/// it.
fn classify(cx: &ConvertContext<'_>, run: &str, t: TypeRef) -> TypeRef {
    let Some(i) = run.rfind('.') else {
        return if PREDECLARED.contains(&run) {
            TypeRef {
                origin: Origin::Builtin,
                ..t
            }
        } else {
            t
        };
    };
    let (path, name) = (&run[..i], &run[i + 1..]);
    let internal = !cx.module.is_empty()
        && (path == cx.module
            || path
                .strip_prefix(cx.module)
                .is_some_and(|r| r.starts_with('/')));
    if internal {
        let id = format!("{path}.{name}");
        let target = if cx.known.contains(&id) {
            Some(id)
        } else {
            t.target.clone()
        };
        return TypeRef {
            origin: Origin::Internal,
            target,
            ..t
        };
    }
    let dotted = path.split('/').next().is_some_and(|f| f.contains('.'));
    TypeRef {
        origin: if dotted {
            Origin::External
        } else {
            Origin::Builtin
        },
        ..t
    }
}
