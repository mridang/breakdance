//! The modifiers of a declaration as javadoc prints them, plus the ones javadoc leaves out.

use crate::languages::java::dump::{MemberKind, Modifier, TypeKind};

/// The modifiers of one declaration.
#[derive(Default)]
pub(crate) struct ModifierList(Vec<Modifier>);

impl ModifierList {
    /// The modifier words of a member's modifier text.
    pub(crate) fn parse(text: &str) -> Self {
        Self(text.split_whitespace().map(Modifier::from_word).collect())
    }

    /// The modifier words of a type's modifier text, without the keyword that names its kind.
    pub(crate) fn parse_type(text: &str) -> Self {
        Self(
            text.split_whitespace()
                .filter(|w| !matches!(*w, "class" | "interface" | "enum" | "record" | "@interface"))
                .map(Modifier::from_word)
                .collect(),
        )
    }

    /// Adds the implicit modifiers of a member that javadoc does not print, from its owner: an
    /// interface's methods are `public` (and `abstract` unless default, static or private), its
    /// fields `public static final`, and enum constants `public static final`.
    pub(crate) fn with_member_implicit(mut self, kind: MemberKind, interface: bool) -> Self {
        match kind {
            MemberKind::Method if interface => {
                if !self
                    .0
                    .iter()
                    .any(|m| matches!(m, Modifier::Private | Modifier::Protected))
                {
                    self.add_missing(&[Modifier::Public]);
                }
                if !self
                    .0
                    .iter()
                    .any(|m| matches!(m, Modifier::Default | Modifier::Static | Modifier::Private))
                {
                    self.add_missing(&[Modifier::Abstract]);
                }
            }
            MemberKind::Field if interface => {
                self.add_missing(&[Modifier::Public, Modifier::Static, Modifier::Final]);
            }
            MemberKind::EnumConstant => {
                self.add_missing(&[Modifier::Public, Modifier::Static, Modifier::Final]);
            }
            _ => {}
        }
        self
    }

    /// Adds the implicit modifiers of a type that javadoc does not print: an interface or
    /// annotation is abstract, a record is final, and a nested type that is not a class is static.
    pub(crate) fn with_type_implicit(mut self, kind: TypeKind, nested: bool) -> Self {
        match kind {
            TypeKind::Interface | TypeKind::AnnotationType => {
                self.add_missing(&[Modifier::Abstract]);
            }
            TypeKind::Record => self.add_missing(&[Modifier::Final]),
            TypeKind::Class | TypeKind::Enum => {}
        }
        if nested && kind != TypeKind::Class {
            self.add_missing(&[Modifier::Static]);
        }
        self
    }

    /// The modifiers in the order javadoc prints them, without duplicates.
    pub(crate) fn into_sorted(self) -> Vec<Modifier> {
        let mut mods = self.0;
        mods.sort_by_key(Modifier::rank);
        mods.dedup();
        mods
    }

    /// Adds each wanted modifier that is not there yet.
    fn add_missing(&mut self, wanted: &[Modifier]) {
        for w in wanted {
            if !self.0.contains(w) {
                self.0.push(w.clone());
            }
        }
    }
}
