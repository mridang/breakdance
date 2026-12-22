//! The members of an object literal type, `{ publish(config: X): void; retries?: number }`, as
//! TypeDoc prints the type of a variable or type alias. Each member is read on its own, so a
//! change to one member is a change to one member and not to the whole type text.

use super::signature::SigText;
use crate::base::html::Brackets;

/// What a member of an object literal type is: a property with its type text, or a method (or a
/// property of a function type) with its signature.
#[derive(Clone)]
pub(crate) enum MemberType {
    /// A property, with its type as written; none when the member names no type.
    Property(Option<String>),
    /// A method, with its parameters and return type.
    Method(SigText),
}

/// One member of an object literal type.
#[derive(Clone)]
pub(crate) struct ObjectMember {
    /// The member's name.
    pub(crate) name: String,
    /// Whether the member is marked `?`.
    pub(crate) optional: bool,
    /// Whether the member is marked `readonly`.
    pub(crate) readonly: bool,
    /// What the member is.
    pub(crate) member: MemberType,
}

/// An object literal type read into its members, in the order the text gives them.
#[derive(Clone)]
pub(crate) struct ObjectLiteral(Vec<ObjectMember>);

impl ObjectLiteral {
    /// Round, square, curly and angle brackets, with `=>` closing nothing.
    const BRACKETS: Brackets = Brackets::with_angles(&["->", "=>"]);

    /// The members of the object literal type `text`, or none when the text is not one, or when
    /// a member is not a named property or method (an index signature or a call signature, for
    /// example). Members are separated by `;` or `,` at the top level.
    pub(crate) fn parse(text: &str) -> Option<ObjectLiteral> {
        let t = text.trim();
        let close = t
            .starts_with('{')
            .then(|| Self::BRACKETS.matching_close(t, 0))??;
        (close + 1 == t.len()).then_some(())?;
        let body = &t[1..close];
        let pieces = Self::BRACKETS.split_trimmed(body, ';', false);
        let members = pieces
            .iter()
            .flat_map(|piece| Self::BRACKETS.split_trimmed(piece, ',', false));
        let members: Option<Vec<ObjectMember>> =
            members.map(|member| ObjectMember::parse(&member)).collect();
        members.map(ObjectLiteral)
    }

    /// The key type and the value type of an object literal type that is only an index signature,
    /// `{ [key: string]: T }`, or none for any other text. A read-only index signature is not one,
    /// since it does not take the writes the signature of a `Record` does.
    pub(crate) fn index_signature(text: &str) -> Option<(String, String)> {
        let t = text.trim();
        let close = t
            .starts_with('{')
            .then(|| Self::BRACKETS.matching_close(t, 0))??;
        (close + 1 == t.len()).then_some(())?;
        let body = t[1..close].trim().trim_end_matches([';', ',']).trim_end();
        let one = Self::BRACKETS.split_top(body, ';').len() == 1
            && Self::BRACKETS.split_top(body, ',').len() == 1;
        one.then_some(())?;
        let key_close = body
            .starts_with('[')
            .then(|| Self::BRACKETS.matching_close(body, 0))??;
        let (_, key) = body[1..key_close].split_once(':')?;
        let value = body[key_close + 1..].trim_start().strip_prefix(':')?;
        Some((
            crate::base::html::collapse_whitespace(key.trim()),
            crate::base::html::collapse_whitespace(value.trim()),
        ))
    }

    /// The members, in the order the text gives them.
    pub(crate) fn members(&self) -> &[ObjectMember] {
        &self.0
    }
}

impl ObjectMember {
    /// The member written as `text`: `name?: T`, `readonly name: T`, `name(a: A): R` or
    /// `name: (a: A) => R`. Anything else, such as `[key: string]: T`, is not a named member.
    pub(crate) fn parse(text: &str) -> Option<ObjectMember> {
        let (readonly, rest) = text
            .trim()
            .strip_prefix("readonly ")
            .map_or((false, text.trim()), |rest| (true, rest.trim_start()));
        let end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .unwrap_or(rest.len());
        let name = &rest[..end];
        let after = &rest[end..];
        let optional = after.starts_with('?');
        let after_mark = after.strip_prefix('?').unwrap_or(after);
        let member = if after_mark.starts_with('(') || after_mark.starts_with('<') {
            let sig = SigText::parse(rest);
            sig.params.as_ref()?;
            MemberType::Method(sig)
        } else {
            let ty = after_mark.strip_prefix(':')?.trim();
            match Self::function_type(name, ty) {
                Some(sig) => MemberType::Method(sig),
                None => MemberType::Property(Some(crate::base::html::collapse_whitespace(ty))),
            }
        };
        (!name.is_empty()).then(|| ObjectMember {
            name: name.to_string(),
            optional,
            readonly,
            member,
        })
    }

    /// The signature of a function type `(a: A) => R` as the method `name(a: A): R`, when the
    /// text is a function type.
    fn function_type(name: &str, ty: &str) -> Option<SigText> {
        let close = ty
            .starts_with('(')
            .then(|| ObjectLiteral::BRACKETS.matching_close(ty, 0))??;
        let params = &ty[1..close];
        let returns = ty[close + 1..].trim_start().strip_prefix("=>")?.trim();
        let text = format!("{name}({params}): {returns}");
        Some(SigText::parse(&text))
    }
}

#[cfg(test)]
#[path = "object.test.rs"]
mod tests;
