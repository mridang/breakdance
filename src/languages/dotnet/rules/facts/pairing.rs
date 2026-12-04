//! A symbol as it stands on both sides of a comparison, and the hits its changes produce.

use super::hit::Hit;
use super::member::Member;
use super::param::Param;

/// One symbol present on both sides: its old form and its new form.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pairing<'a> {
    /// The symbol in the old snapshot.
    before: &'a Member,
    /// The same symbol in the new snapshot.
    after: &'a Member,
}

impl<'a> Pairing<'a> {
    /// Pairs the old and the new form of one symbol.
    pub(crate) fn new(before: &'a Member, after: &'a Member) -> Self {
        Self { before, after }
    }

    /// A hit located at the new form, when the condition holds.
    fn hit_when(&self, condition: bool) -> Option<Hit> {
        condition.then(|| self.after.hit(Vec::new()))
    }

    /// A hit located at the new form of the symbol, naming one of its parameters.
    fn param_hit(&self, param: &Param) -> Hit {
        self.after.hit(vec![("param", param.name.clone())])
    }

    /// A hit when the symbol gains the modifier keyword it did not have before.
    pub(crate) fn became(&self, word: &str) -> Option<Hit> {
        self.hit_when(!self.before.has(word) && self.after.has(word))
    }

    /// A hit when a field gains the `readonly` modifier. Other symbols are not compared.
    pub(crate) fn became_readonly_field(&self) -> Option<Hit> {
        if self.after.is_field() {
            self.became("readonly")
        } else {
            None
        }
    }

    /// A hit when the symbol changes kind word, such as class to interface. The hit keeps the
    /// old kind word, and names the new one as `{new_kind}`.
    pub(crate) fn kind_changed(&self) -> Option<Hit> {
        (self.before.kind_word != self.after.kind_word).then(|| Hit {
            kind: self.before.kind_word.clone(),
            ..self
                .after
                .hit(vec![("new_kind", self.after.kind_word.clone())])
        })
    }

    /// A hit when the symbol becomes less visible, naming the new visibility.
    pub(crate) fn narrowed_visibility(&self) -> Option<Hit> {
        match (self.before.reach(), self.after.reach()) {
            (Some(before), Some(after)) if after.is_narrower_than(before) => Some(
                self.after
                    .hit(vec![("visibility", after.word().to_owned())]),
            ),
            _ => None,
        }
    }

    /// A hit when a member that others may override stops being `virtual` or `abstract`, and the
    /// new form is neither of them nor an override.
    pub(crate) fn lost_override_point(&self) -> Option<Hit> {
        let before_overridable = self.before.is_virtual() || self.before.is_abstract();
        let after_overridable =
            self.after.is_virtual() || self.after.is_abstract() || self.after.is_override();
        self.hit_when(before_overridable && !after_overridable)
    }

    /// A hit when the member changes between `static` and instance.
    pub(crate) fn toggled_static(&self) -> Option<Hit> {
        self.hit_when(self.before.is_static() != self.after.is_static())
    }

    /// A hit when a property loses the public or protected setter that callers used.
    pub(crate) fn lost_setter(&self) -> Option<Hit> {
        self.hit_when(self.before.has_api_setter() && !self.after.has_api_setter())
    }

    /// Hits for each type parameter, matched by name, that gains a bound it did not have. A count
    /// or name change is not a bound change, so no hit is made then.
    pub(crate) fn added_constraints(&self) -> Vec<Hit> {
        if self.before.type_params.len() != self.after.type_params.len() {
            return Vec::new();
        }
        self.before
            .type_params
            .iter()
            .zip(&self.after.type_params)
            .filter(|(before, after)| before.name == after.name && after.gained_bound_over(before))
            .map(|(_, after)| self.after.hit(vec![("type_param", after.name.clone())]))
            .collect()
    }

    /// A hit when the declared type of a field or property changes, with the old and new text.
    pub(crate) fn retyped(&self) -> Option<Hit> {
        (self.before.ty != self.after.ty).then(|| {
            self.after.hit(vec![
                ("old", self.before.ty.or_none()),
                ("new", self.after.ty.or_none()),
            ])
        })
    }

    /// A hit when a method's return type changes. A symbol that only gains a signature is not one.
    pub(crate) fn returns_changed(&self) -> Option<Hit> {
        match (&self.before.signature, &self.after.signature) {
            (Some(before), Some(after)) if before != after => Some(
                self.after
                    .hit(vec![("old", before.or_none()), ("new", after.or_none())]),
            ),
            _ => None,
        }
    }

    /// Hits for each parameter, matched by name, whose type changes.
    pub(crate) fn retyped_parameters(&self) -> Vec<Hit> {
        self.before
            .params
            .iter()
            .filter_map(|before| {
                self.after
                    .param(&before.name)
                    .filter(|after| after.ty != before.ty)
                    .map(|after| {
                        self.after.hit(vec![
                            ("param", before.name.clone()),
                            ("old", before.ty.or_none()),
                            ("new", after.ty.or_none()),
                        ])
                    })
            })
            .collect()
    }

    /// Hits for each parameter, matched by name, that the new form no longer has.
    pub(crate) fn removed_parameters(&self) -> Vec<Hit> {
        self.before
            .params
            .iter()
            .filter(|before| self.after.param(&before.name).is_none())
            .map(|before| self.param_hit(before))
            .collect()
    }

    /// A hit when the base type or the list of interfaces changes.
    pub(crate) fn supertypes_changed(&self) -> Option<Hit> {
        self.hit_when(self.before.supertypes != self.after.supertypes)
    }

    /// A hit when the names of the type parameters change, or their count does.
    pub(crate) fn type_parameters_changed(&self) -> Option<Hit> {
        self.hit_when(self.before.type_param_names() != self.after.type_param_names())
    }

    /// A hit when a `const` symbol's written value changes. A value missing on either side is
    /// not compared.
    pub(crate) fn value_changed(&self) -> Option<Hit> {
        let both_written = matches!(
            (&self.before.value, &self.after.value),
            (Some(before), Some(after)) if before != after
        );
        self.hit_when(self.after.is_const() && both_written)
    }

    /// Hits for each parameter, matched by name, whose written default value changes.
    pub(crate) fn changed_defaults(&self) -> Vec<Hit> {
        self.after
            .params
            .iter()
            .filter(|after| {
                self.before
                    .param(&after.name)
                    .is_some_and(|before| before.default_differs(after))
            })
            .map(|after| self.param_hit(after))
            .collect()
    }

    /// Hits for each parameter that was optional and is now required.
    pub(crate) fn made_required(&self) -> Vec<Hit> {
        self.after
            .params
            .iter()
            .filter(|after| {
                after.is_required()
                    && self
                        .before
                        .param(&after.name)
                        .is_some_and(|before| before.optional)
            })
            .map(|after| self.param_hit(after))
            .collect()
    }

    /// Hits for each new required parameter that the old form did not have.
    pub(crate) fn added_required(&self) -> Vec<Hit> {
        self.after
            .params
            .iter()
            .filter(|after| after.is_required() && self.before.param(&after.name).is_none())
            .map(|after| self.param_hit(after))
            .collect()
    }

    /// Hits for each parameter that changes between a value and a variadic form. A change that
    /// involves `ref` or `out` passing is not one.
    pub(crate) fn changed_kinds(&self) -> Vec<Hit> {
        self.after
            .params
            .iter()
            .filter(|after| {
                self.before.param(&after.name).is_some_and(|before| {
                    before.kind_differs(after) && !before.is_by_ref() && !after.is_by_ref()
                })
            })
            .map(|after| self.param_hit(after))
            .collect()
    }

    /// Hits for each parameter that starts or stops being passed by reference.
    pub(crate) fn changed_passing(&self) -> Vec<Hit> {
        self.after
            .params
            .iter()
            .filter(|after| {
                self.before.param(&after.name).is_some_and(|before| {
                    before.kind_differs(after) && (before.is_by_ref() || after.is_by_ref())
                })
            })
            .map(|after| self.param_hit(after))
            .collect()
    }
}
