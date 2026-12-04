//! One parameter of a callable, as the model holds it and as the input keeps it in `ext`.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::ext::Field;
use crate::languages::php::input::Parameter;
use crate::model::*;
use std::collections::BTreeMap;

impl Parameter {
    /// The native parameter: its kind from the variadic and by-reference flags.
    pub(crate) fn native(&self, ctx: &Ctx, ns: &str) -> Param {
        let kind = if self.variadic {
            ParamKind::Variadic
        } else if self.by_ref {
            ParamKind::ByRef
        } else {
            ParamKind::Positional
        };
        Param {
            name: self.name.clone(),
            kind,
            ty: self.ty.as_ref().map(|t| t.native(ctx, ns)),
            optional: self.optional || self.variadic,
            default: self.default.clone(),
        }
    }

    /// The parameter as the input holds it, one object of the callable's `parameters` in `ext`.
    /// Its flags are kept only when they are true.
    pub(crate) fn input_field(&self) -> Field {
        let mut fields = BTreeMap::new();
        fields.insert("name".to_string(), Field::Text(self.name.clone()));
        if let Some(n) = self.position {
            fields.insert("position".to_string(), Field::Number(n));
        }
        let flags = [
            (
                "type_nullable",
                self.ty.as_ref().is_some_and(|t| t.nullable),
            ),
            ("optional", self.optional),
            ("variadic", self.variadic),
            ("byRef", self.by_ref),
        ];
        for (key, on) in flags {
            if on {
                fields.insert(key.to_string(), Field::Flag(true));
            }
        }
        Field::Object(fields)
    }
}
