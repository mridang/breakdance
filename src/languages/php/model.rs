//! The language's own model of the pages: the classes, their members and the namespace-level
//! functions that the HTML page readers return. The converter (`convert`) turns them into symbols.
//! Only what the pages show is held here, so a field the pages never give does not exist.

use std::iter::once;

/// The class-like entries and the namespace-level functions read from one set of pages.
pub(crate) struct Input {
    /// The class-like entries, in page order.
    pub(crate) classes: Vec<Class>,
    /// The namespace-level functions, in page order.
    pub(crate) functions: Vec<Method>,
}

/// The kind of a class-like entry, as the page's article token gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClassKind {
    /// A class.
    Class,
    /// An interface.
    Interface,
    /// A trait.
    Trait,
    /// An enum.
    Enum,
}

impl ClassKind {
    /// The kind word, as it is kept in `ext["kind"]`.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ClassKind::Class => "class",
            ClassKind::Interface => "interface",
            ClassKind::Trait => "trait",
            ClassKind::Enum => "enum",
        }
    }
}

/// One class-like entry: a class, interface, trait or enum, with its members.
pub(crate) struct Class {
    /// The fully qualified name, such as `Ns\Cls`.
    pub(crate) name: String,
    /// The kind of the entry.
    pub(crate) kind: ClassKind,
    /// Whether the class is abstract.
    pub(crate) is_abstract: bool,
    /// Whether the class is final.
    pub(crate) is_final: bool,
    /// The file the class is declared in, when the page names it.
    pub(crate) file: Option<String>,
    /// The docblock summary, as a docblock string.
    pub(crate) doc_comment: Option<String>,
    /// The class constants.
    pub(crate) constants: Vec<ClassConst>,
    /// The properties.
    pub(crate) properties: Vec<Prop>,
    /// The methods.
    pub(crate) methods: Vec<Method>,
}

/// One method, or one namespace-level function (which has no visibility, so it is empty).
pub(crate) struct Method {
    /// The name. A namespace-level function carries its namespace.
    pub(crate) name: String,
    /// The PHP visibility word, empty for a function.
    pub(crate) visibility: String,
    /// Whether the method is static.
    pub(crate) is_static: bool,
    /// Whether the method is abstract (an interface method counts).
    pub(crate) is_abstract: bool,
    /// Whether the method is final.
    pub(crate) is_final: bool,
    /// The declared return type, when the page shows one.
    pub(crate) return_type: Option<Ty>,
    /// The parameters, in declaration order.
    pub(crate) parameters: Vec<Parameter>,
    /// The docblock summary, as a docblock string.
    pub(crate) doc_comment: Option<String>,
    /// Whether the method is deprecated.
    pub(crate) deprecated: bool,
    /// The line the declaration starts on, when the page gives it.
    pub(crate) line: Option<u64>,
}

/// One parameter of a method or function. `default` is the default as PHP source text.
pub(crate) struct Parameter {
    /// The parameter name, without its `$`.
    pub(crate) name: String,
    /// The position among the parameters.
    pub(crate) position: Option<u64>,
    /// The declared type, when the page shows one.
    pub(crate) ty: Option<Ty>,
    /// Whether the parameter may be omitted.
    pub(crate) optional: bool,
    /// Whether the parameter is variadic.
    pub(crate) variadic: bool,
    /// Whether the parameter is passed by reference.
    pub(crate) by_ref: bool,
    /// The default value as PHP source text.
    pub(crate) default: Option<String>,
}

/// One property, with its flags, default and docblock.
pub(crate) struct Prop {
    /// The property name, without its `$`.
    pub(crate) name: String,
    /// The PHP visibility word.
    pub(crate) visibility: String,
    /// Whether the property is static.
    pub(crate) is_static: bool,
    /// Whether the property is readonly.
    pub(crate) readonly: bool,
    /// Whether the property has a default value.
    pub(crate) has_default: bool,
    /// The default value, when there is one.
    pub(crate) default: Literal,
    /// The docblock summary, as a docblock string.
    pub(crate) doc_comment: Option<String>,
    /// Whether the property is deprecated.
    pub(crate) deprecated: bool,
}

/// One class constant with its native type, when the page shows one.
pub(crate) struct ClassConst {
    /// The constant name.
    pub(crate) name: String,
    /// The PHP visibility word.
    pub(crate) visibility: String,
    /// Whether the constant is final.
    pub(crate) is_final: bool,
    /// The native type, when the page shows one.
    pub(crate) ty: Option<Ty>,
    /// The value.
    pub(crate) value: Literal,
    /// The docblock summary, as a docblock string.
    pub(crate) doc_comment: Option<String>,
    /// Whether the constant is deprecated.
    pub(crate) deprecated: bool,
}

/// A native type as the page shows it, with its nullable flag.
pub(crate) struct Ty {
    /// The type text as the page shows it.
    pub(crate) text: String,
    /// Whether the type admits null: a `?` prefix or a `null` member of a union.
    pub(crate) nullable: bool,
}

impl Ty {
    /// The type of a rendered type text, with its nullable flag; `None` when the text is empty.
    /// A `?` prefix or a `null` member of a union makes the type nullable.
    pub(crate) fn from_text(text: &str) -> Option<Ty> {
        if text.is_empty() {
            return None;
        }
        let nullable =
            text.starts_with('?') || text.split('|').any(|p| p.eq_ignore_ascii_case("null"));
        Some(Ty {
            text: text.to_string(),
            nullable,
        })
    }
}

/// A literal value of a default or a constant, read from the page's source text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Literal {
    /// The `null` keyword.
    Null,
    /// A boolean keyword.
    Bool(bool),
    /// An integer, or an integer expression that evaluates to one.
    Int(i64),
    /// A finite float. The page's non-finite spellings are read as `Null`.
    Float(f64),
    /// Any other source text, kept as written.
    Str(String),
}

impl Literal {
    /// Reads a default from the page: null, booleans, numbers and integer expressions, or else the
    /// source text. phpDocumentor writes the keywords with a leading namespace `\`, as `\null`. A
    /// non-finite float spelling (`inf`, `nan`) is read as null, as it cannot be written in JSON.
    pub(crate) fn from_source(src: &str) -> Literal {
        match src.trim_start_matches('\\') {
            "null" => Literal::Null,
            "true" => Literal::Bool(true),
            "false" => Literal::Bool(false),
            _ => src
                .parse::<i64>()
                .map(Literal::Int)
                .or_else(|_| {
                    src.parse::<f64>().map(|f| {
                        if f.is_finite() {
                            Literal::Float(f)
                        } else {
                            Literal::Null
                        }
                    })
                })
                .or_else(|_| {
                    IntExpr::parse(src)
                        .and_then(|e| e.value())
                        .map(Literal::Int)
                        .ok_or(())
                })
                .unwrap_or_else(|_| Literal::Str(src.to_string())),
        }
    }
}

/// Integer constant expressions in a phpDocumentor default, such as `101 + 5`. phpDocumentor prints
/// the source text, so the value PHP computes is worked out here, with `*` binding tighter than `+`
/// and `-`, which are left associative.
pub(crate) struct IntExpr {
    /// The first number of the expression.
    first: i64,
    /// Each operator with the number after it, in order.
    rest: Vec<(char, i64)>,
}

/// The tokens read so far: each number or operator, and the digits of a number still being read.
#[derive(Default)]
struct Lex {
    /// The finished tokens: a number, or an operator (`Err`).
    items: Vec<Result<i64, char>>,
    /// The digits of the number being read.
    digits: String,
}

/// Reads one character into the tokens. `None` when the character is not part of an expression.
fn lex_step(lex: Lex, c: char) -> Option<Lex> {
    if c.is_ascii_digit() {
        return Some(Lex {
            digits: format!("{}{c}", lex.digits),
            ..lex
        });
    }
    let number = match lex.digits.as_str() {
        "" => None,
        digits => Some(Ok(digits.parse().ok()?)),
    };
    let op = match c {
        '+' | '-' | '*' => Some(Err(c)),
        c if c.is_whitespace() => None,
        _ => return None,
    };
    Some(Lex {
        items: lex.items.into_iter().chain(number).chain(op).collect(),
        digits: String::new(),
    })
}

impl IntExpr {
    /// Splits the text into its first number and the (operator, number) pairs after it. Whitespace
    /// is free, and any other character, or two numbers in a row, makes the text not an expression.
    pub(crate) fn parse(src: &str) -> Option<IntExpr> {
        let items = src
            .chars()
            .chain(once(' '))
            .try_fold(Lex::default(), lex_step)?
            .items;
        let first = match items.first() {
            Some(Ok(n)) => *n,
            _ => return None,
        };
        let rest = items[1..]
            .chunks(2)
            .map(|pair| match pair {
                [Err(op), Ok(n)] => Some((*op, *n)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        Some(IntExpr { first, rest })
    }

    /// The value of the expression, or `None` for a bare number or an overflowing result.
    pub(crate) fn value(&self) -> Option<i64> {
        if self.rest.is_empty() {
            return None;
        }
        let acc = self.rest.iter().try_fold(
            Sum {
                sum: 0,
                sign: 1,
                term: self.first,
            },
            |acc, &(op, n)| match op {
                '*' => Some(Sum {
                    term: acc.term.checked_mul(n)?,
                    ..acc
                }),
                _ => Some(Sum {
                    sum: acc.sum.checked_add(acc.sign.checked_mul(acc.term)?)?,
                    sign: if op == '+' { 1 } else { -1 },
                    term: n,
                }),
            },
        )?;
        acc.sum.checked_add(acc.sign.checked_mul(acc.term)?)
    }
}

/// The running total of an expression: the sum of the finished terms, the sign of the term being
/// built, and that term.
#[derive(Clone, Copy)]
struct Sum {
    /// The sum of the finished terms.
    sum: i64,
    /// The sign the current term is added with.
    sign: i64,
    /// The current term.
    term: i64,
}

#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
