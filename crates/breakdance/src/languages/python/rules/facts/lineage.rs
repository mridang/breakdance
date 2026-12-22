//! Whether one class the pages name is the other, or a subclass of it. The rules that compare
//! annotations and bases read it, so a return type that narrows to a subclass, a parameter that
//! widens to a superclass and a base replaced by a subclass of it are not reported. Only what the
//! pages show is read: the bases of the classes the documentation lists, and the builtin classes
//! the table below names.

use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;

/// The builtin classes and the classes they inherit from directly.
const INHERITS: &[(&str, &str)] = &[
    ("bool", "int"),
    ("OrderedDict", "dict"),
    ("defaultdict", "dict"),
    ("Counter", "dict"),
    ("Exception", "BaseException"),
    ("GeneratorExit", "BaseException"),
    ("KeyboardInterrupt", "BaseException"),
    ("SystemExit", "BaseException"),
    ("ArithmeticError", "Exception"),
    ("AssertionError", "Exception"),
    ("AttributeError", "Exception"),
    ("BufferError", "Exception"),
    ("EOFError", "Exception"),
    ("ImportError", "Exception"),
    ("LookupError", "Exception"),
    ("MemoryError", "Exception"),
    ("NameError", "Exception"),
    ("OSError", "Exception"),
    ("ReferenceError", "Exception"),
    ("RuntimeError", "Exception"),
    ("StopAsyncIteration", "Exception"),
    ("StopIteration", "Exception"),
    ("SyntaxError", "Exception"),
    ("SystemError", "Exception"),
    ("TypeError", "Exception"),
    ("ValueError", "Exception"),
    ("Warning", "Exception"),
    ("FloatingPointError", "ArithmeticError"),
    ("OverflowError", "ArithmeticError"),
    ("ZeroDivisionError", "ArithmeticError"),
    ("ModuleNotFoundError", "ImportError"),
    ("IndexError", "LookupError"),
    ("KeyError", "LookupError"),
    ("UnboundLocalError", "NameError"),
    ("BlockingIOError", "OSError"),
    ("ChildProcessError", "OSError"),
    ("ConnectionError", "OSError"),
    ("FileExistsError", "OSError"),
    ("FileNotFoundError", "OSError"),
    ("InterruptedError", "OSError"),
    ("IsADirectoryError", "OSError"),
    ("NotADirectoryError", "OSError"),
    ("PermissionError", "OSError"),
    ("ProcessLookupError", "OSError"),
    ("TimeoutError", "OSError"),
    ("BrokenPipeError", "ConnectionError"),
    ("ConnectionAbortedError", "ConnectionError"),
    ("ConnectionRefusedError", "ConnectionError"),
    ("ConnectionResetError", "ConnectionError"),
    ("NotImplementedError", "RuntimeError"),
    ("RecursionError", "RuntimeError"),
    ("IndentationError", "SyntaxError"),
    ("TabError", "IndentationError"),
    ("UnicodeError", "ValueError"),
    ("UnicodeDecodeError", "UnicodeError"),
    ("UnicodeEncodeError", "UnicodeError"),
    ("UnicodeTranslateError", "UnicodeError"),
    ("BytesWarning", "Warning"),
    ("DeprecationWarning", "Warning"),
    ("EncodingWarning", "Warning"),
    ("FutureWarning", "Warning"),
    ("ImportWarning", "Warning"),
    ("PendingDeprecationWarning", "Warning"),
    ("ResourceWarning", "Warning"),
    ("RuntimeWarning", "Warning"),
    ("SyntaxWarning", "Warning"),
    ("UnicodeWarning", "Warning"),
    ("UserWarning", "Warning"),
];

/// The classes a type checker accepts where a wider one is written, though they do not inherit
/// from it: an `int` is accepted for a `float`, and a `float` or an `int` for a `complex`.
const PROMOTES: &[(&str, &str)] = &[("int", "float"), ("float", "complex"), ("int", "complex")];

/// How far up the classes the lookup goes before it gives up, which ends a cycle of bases.
const DEPTH: usize = 16;

/// The classes of a change's two sides, read from the point of view of one old and one new symbol:
/// the names an annotation or a base uses are resolved in the scope of the symbol it is written on.
pub(crate) struct Lineage<'a> {
    old: &'a Side,
    new: &'a Side,
    old_scope: &'a Symbol,
    new_scope: &'a Symbol,
}

impl<'a> Lineage<'a> {
    /// The lineage seen from the old symbol and the new symbol at the same path.
    pub(crate) fn of(change: &'a Change, old: &'a Symbol, new: &'a Symbol) -> Self {
        Self {
            old: change.base(),
            new: change.head(),
            old_scope: old,
            new_scope: new,
        }
    }

    /// Whether the new annotation member `new` is the old member `old`, or a class that inherits
    /// from it or is accepted where it is written. A value of the new type is then a value of the
    /// old one.
    pub(crate) fn narrower(&self, new: &str, old: &str) -> bool {
        let child = Self::resolve(self.new, self.new_scope, new);
        let ancestor = Self::resolve(self.old, self.old_scope, old);
        self.walk(&child, &ancestor, true, 0)
    }

    /// Whether the new annotation member `new` is the old member `old`, or a class it inherits
    /// from or accepts. A value of the old type is then a value of the new one.
    pub(crate) fn wider(&self, old: &str, new: &str) -> bool {
        let child = Self::resolve(self.old, self.old_scope, old);
        let ancestor = Self::resolve(self.new, self.new_scope, new);
        self.walk(&child, &ancestor, true, 0)
    }

    /// Whether a base the old class lists, written `base`, is still a base of the new class: the
    /// new class lists it, or lists a class that inherits from it.
    pub(crate) fn kept(&self, base: &str) -> bool {
        let ancestor = Self::resolve(self.old, self.old_scope, base);
        self.new_scope
            .shape()
            .related("extends")
            .into_iter()
            .map(|text| Self::resolve(self.new, self.new_scope, text))
            .any(|child| self.walk(&child, &ancestor, false, 0))
    }

    /// Whether the class `child` is `ancestor`, or inherits from it through the builtin classes
    /// and the bases the new side documents. `promoted` also counts the classes a type checker
    /// accepts in place of a wider number type.
    fn walk(&self, child: &str, ancestor: &str, promoted: bool, depth: usize) -> bool {
        let (child, ancestor) = (Self::plain(child), Self::plain(ancestor));
        if child == ancestor {
            return true;
        }
        if depth >= DEPTH {
            return false;
        }
        let builtin = INHERITS.iter().chain(if promoted { PROMOTES } else { &[] });
        let known = builtin
            .filter(|(sub, _)| *sub == child)
            .any(|(_, parent)| self.walk(parent, ancestor, promoted, depth + 1));
        known
            || self.new.get(child).is_some_and(|class| {
                class.shape().related("extends").into_iter().any(|text| {
                    let base = Self::resolve(self.new, class, text);
                    self.walk(&base, ancestor, promoted, depth + 1)
                })
            })
    }

    /// The name without a `builtins.` prefix, which pdoc writes for a builtin base.
    fn plain(name: &str) -> &str {
        name.strip_prefix("builtins.").unwrap_or(name)
    }

    /// The name `text` stands for when it is written at `from`. A symbol of that name in the scope
    /// that holds `from`, or in a scope that holds that one, names itself, or the target it is an
    /// import alias of. Otherwise the text stands.
    fn resolve(side: &Side, from: &Symbol, text: &str) -> String {
        let text = text.trim();
        let Some(symbol) = Self::named(side, from, text) else {
            return text.to_string();
        };
        match symbol.shape().attribute("ext.alias_of") {
            Some(raw) => serde_json::from_str(raw).unwrap_or_else(|_| raw.to_string()),
            None => symbol.qualified().to_string(),
        }
    }

    /// The symbol of that name in the scope that holds `from`, or in a scope that holds that one,
    /// or at the top of the side.
    fn named<'s>(side: &'s Side, from: &Symbol, text: &str) -> Option<&'s Symbol> {
        let mut scope = side.parent_of(from);
        while let Some(holder) = scope {
            if let Some(found) = side.get(&format!("{}.{text}", holder.qualified())) {
                return Some(found);
            }
            scope = side.parent_of(holder);
        }
        side.get(text)
    }

    /// The old and the new annotation text, each with a name that is an alias of a type written as
    /// that type, so `IntAlias` after `IntAlias = int` reads as `int`.
    pub(crate) fn seen(&self, old: &str, new: &str) -> (String, String) {
        (
            Self::unaliased(self.old, self.old_scope, old),
            Self::unaliased(self.new, self.new_scope, new),
        )
    }

    /// The type a bare name stands for when the side declares it as an alias of a type, a variable
    /// whose value is a type expression or an annotated type alias, followed through aliases of
    /// aliases. Any other text stands.
    fn unaliased(side: &Side, from: &Symbol, text: &str) -> String {
        let mut text = text.trim().to_string();
        for _ in 0..DEPTH {
            let target = Self::named(side, from, &text).and_then(Self::aliased_type);
            match target {
                Some(next) if next != text => text = next,
                _ => break,
            }
        }
        text
    }

    /// The type a symbol is an alias of, when it is one: an annotated type alias, or an attribute
    /// whose value is a type expression and not a call.
    fn aliased_type(symbol: &Symbol) -> Option<String> {
        let text = if symbol.is_kind(SymbolKind::TypeAlias) {
            symbol.type_text()
        } else if matches!(
            symbol.kind(),
            Some(SymbolKind::Variable | SymbolKind::Constant | SymbolKind::Field)
        ) {
            symbol.value_text()
        } else {
            None
        };
        text.map(str::trim)
            .filter(|text| !text.is_empty() && !text.contains('('))
            .map(String::from)
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "lineage.test.rs"]
mod tests;
