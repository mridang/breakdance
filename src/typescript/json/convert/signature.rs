//! Converts type parameters, signatures and the repo-relative source path of a symbol.

use super::*;

impl<'a> Ctx<'a> {
    pub(crate) fn tparams(&mut self, owner: &Value) -> Vec<TypeParam> {
        list(owner, "typeParameters")
            .iter()
            .map(|p| TypeParam {
                name: name_of(p).to_string(),
                bounds: p.get("type").map(|t| vec![self.tr(t)]).unwrap_or_default(),
                variance: st(p, "varianceModifier").map(String::from),
                default: p.get("default").map(|d| self.tr(d)),
            })
            .collect()
    }

    pub(crate) fn signature(&mut self, sig: &Value) -> Signature {
        let params = list(sig, "parameters")
            .iter()
            .map(|p| Param {
                name: name_of(p).to_string(),
                kind: if flag(p, "isRest") {
                    ParamKind::Variadic
                } else {
                    ParamKind::Positional
                },
                ty: p.get("type").map(|t| self.tr(t)),
                optional: flag(p, "isOptional") || p.get("defaultValue").is_some(),
                default: st(p, "defaultValue").map(String::from),
            })
            .collect();
        Signature {
            params,
            returns: sig.get("type").map(|t| self.tr(t)),
            throws: vec![],
        }
    }

    /// TypeDoc's `fileName` is relative to its entry-point directory (`index.ts`); the
    /// repo-relative spelling (`src/index.ts`) is recovered from the paths it also records.
    pub(crate) fn repo_path(&self, file: &str) -> String {
        let f = file.replace('\\', "/");
        let f = f.trim_start_matches("./");
        let tail = format!("/{f}");
        self.known_files
            .iter()
            .find(|p| p.as_str() == f || p.ends_with(&tail))
            .cloned()
            .unwrap_or_else(|| f.to_string())
    }
}
