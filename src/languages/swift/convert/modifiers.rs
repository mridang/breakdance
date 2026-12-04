//! The modifiers of a symbol: the keywords before its introducer, the access modifier and the
//! implied `static`.

use crate::languages::swift::dump::Sym;
use crate::model::{Kind, Symbol};

/// The modifiers before the introducer, plus the access modifier and an implied `static`. A `let`
/// variable becomes a constant, which is recorded on the symbol.
pub(super) fn modifiers(
    s: &Sym,
    kid: &str,
    intro: Option<usize>,
    extra: Option<&str>,
    sym: &mut Symbol,
) -> Vec<String> {
    let mut mods: Vec<String> = Vec::new();
    if let Some(m) = extra {
        mods.push(m.into());
    }
    if let Some(i) = intro {
        for f in &s.decl[..i] {
            if f.kind == "keyword" {
                mods.push(f.spelling.clone());
            }
        }
        let intro_sp = s.decl[i].spelling.as_str();
        if matches!(intro_sp, "actor" | "let") {
            mods.push(intro_sp.into());
        }
        if intro_sp == "let" && kid == "swift.var" {
            sym.kind = Kind::Constant;
        }
    }
    if kid.contains(".type.") && !mods.iter().any(|m| m == "static" || m == "class") {
        mods.push("static".into());
    }
    mods
}
