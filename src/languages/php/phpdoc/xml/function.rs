//! One namespace-level function. Its symbol has the id `name()` and is public.

use super::callable::Callable;
use super::declaration::Declaration;
use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::namespace::Namespace;
use crate::model::*;

/// One function declaration of the project.
pub(crate) struct Function<'a> {
    declaration: Declaration<'a>,
}

impl<'a> Function<'a> {
    pub(crate) fn new(declaration: Declaration<'a>) -> Self {
        Self { declaration }
    }

    /// The symbol of the function, with the namespace it is declared in.
    pub(crate) fn symbol(&self, ctx: &Ctx) -> Symbol {
        let fq = self.declaration.full_name();
        let ns = Namespace::of(&fq).as_str();
        let mut s = Symbol::new(
            format!("{fq}()"),
            Kind::Function,
            self.declaration.short_name(),
        );
        Callable::new(self.declaration.file(), self.declaration.element()).fill(ctx, ns, &mut s);
        s.visibility = Visibility::Public;
        s
    }
}
