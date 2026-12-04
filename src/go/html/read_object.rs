//! Reads one page object into the declarations of its package, warning for anything it cannot.

use super::context::Context;
use super::declared::Declared;
use super::func_decl::FuncDecl;
use super::go_sig::GoSig;
use super::type_decl::TypeDecl;
use super::value_decl::ValueDecl;
use super::visibility::Visibility;
use crate::base::html::Entry;

impl Declared {
    /// Reads one object by its kind: a value block, a function, a method or a type. Anything else,
    /// or an object without a declaration, is reported as a warning instead.
    pub(super) fn read(&mut self, object: Entry<GoSig>, path: &str, vis: Visibility) {
        let Entry {
            kind,
            path: id,
            docs,
            sig,
            ..
        } = object;
        let docs = docs.unwrap_or_default();
        let GoSig {
            data_kind,
            decl,
            extra,
            links,
        } = sig;
        let Some(decl) = decl else {
            self.warnings.push(format!("{id}: no declaration block"));
            return;
        };
        let ctx = Context {
            own: path,
            vis,
            links: &links,
        };
        let understood = match kind {
            "value" => {
                let values = ValueDecl {
                    text: &decl,
                    doc: &docs,
                    ctx: &ctx,
                }
                .specs();
                self.values.extend(values);
                return;
            }
            "function" => {
                let spec = FuncDecl {
                    text: &decl,
                    doc: &docs,
                    ctx: &ctx,
                }
                .spec();
                spec.map(|f| self.funcs.push(f)).is_some()
            }
            "method" => {
                let spec = FuncDecl {
                    text: &decl,
                    doc: &docs,
                    ctx: &ctx,
                }
                .spec();
                let owner = id.split('.').next().unwrap_or("").to_string();
                spec.map(|f| self.methods.push((owner, f))).is_some()
            }
            "type" => {
                let spec = TypeDecl {
                    text: &decl,
                    doc: &docs,
                    ctx: &ctx,
                }
                .spec();
                spec.map(|t| self.types.push(t)).is_some()
            }
            _ => {
                self.warnings
                    .push(format!("{id}: unknown data-kind `{data_kind}`"));
                return;
            }
        };
        if !understood {
            self.warnings
                .push(format!("{id}: declaration not understood"));
        }
        for e in extra {
            let values = ValueDecl {
                text: &e,
                doc: "",
                ctx: &ctx,
            }
            .specs();
            self.values.extend(values);
        }
    }
}
