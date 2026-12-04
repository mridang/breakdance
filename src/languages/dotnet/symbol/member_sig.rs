//! Attaches the parameters and the signature or type of a member symbol.

use crate::languages::dotnet::ext;
use crate::languages::dotnet::member::callable::Callable;
use crate::languages::dotnet::text::split::top_level_eq;
use crate::model::*;

/// Records the parameter extensions of a callable member, and flags a parameter list that does not
/// match.
pub(crate) fn attach_params(
    s: &mut Symbol,
    sig: &Option<Callable>,
    mid: &str,
    unresolved: &mut Vec<Unresolved>,
) {
    let Some(cs) = sig else {
        return;
    };
    if !cs.param_ext.is_empty() {
        ext::set(&mut s.ext, "parameters", ext::parameters(&cs.param_ext));
    }
    if !cs.in_params.is_empty() {
        ext::set(&mut s.ext, "in_params", cs.in_params.clone());
    }
    if !cs.matched {
        unresolved.push(Unresolved {
            symbol: Some(mid.to_string()),
            reason:
                "C# parameter list does not match the DocFX parameters; modifiers and defaults \
            not applied"
                    .into(),
        });
    }
}

/// Sets the signature or the type of a member from its kind; a void method has no return type.
pub(crate) fn attach_signature(
    s: &mut Symbol,
    kind: Kind,
    indexer: bool,
    sig: Option<Callable>,
    void: bool,
    returns: Option<TypeRef>,
) {
    match kind {
        Kind::Constructor | Kind::Method => {
            if let Some(cs) = sig {
                s.signature = Some(Signature {
                    params: cs.params,
                    returns: if void { None } else { returns },
                    throws: vec![],
                });
            }
        }
        Kind::Property if indexer => {
            if let Some(cs) = sig {
                s.signature = Some(Signature {
                    params: cs.params,
                    returns: returns.clone(),
                    throws: vec![],
                });
            }
            s.ty = returns;
        }
        Kind::Property | Kind::Field | Kind::Constant | Kind::Event => {
            s.ty = returns;
        }
        _ => {}
    }
}

/// Sets the written value of a constant or an enum case from its declaration text.
pub(crate) fn attach_value(s: &mut Symbol, kind: Kind, rest: &str) {
    if matches!(kind, Kind::Constant | Kind::EnumCase) {
        s.value = top_level_eq(rest).map(|e| rest[e + 1..].trim().to_string());
    }
}
