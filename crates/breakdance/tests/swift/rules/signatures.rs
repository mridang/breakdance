//! Signature changes that callers survive and the neighbouring ones they do not: a parameter that
//! accepts more, a result that is more specific, a renamed generic parameter, `@escaping` and
//! `async`.

use crate::common::{lib_module, lib_page, page_findings, tokens};

/// What a test says about the function `f`: its generic parameters with a bound each, its
/// parameters as `(label, type)`, its tail (`async`, `throws`) and its return type.
struct Func {
    generics: Vec<(&'static str, Option<&'static str>)>,
    params: Vec<(&'static str, &'static str)>,
    asynchronous: bool,
    returns: Option<&'static str>,
}

impl Func {
    fn none() -> Func {
        Func {
            generics: vec![],
            params: vec![],
            asynchronous: false,
            returns: None,
        }
    }

    /// The pages of the module with the function.
    fn pages(&self) -> Vec<String> {
        let mut pairs: Vec<(&str, String)> = vec![
            ("keyword", "func".into()),
            ("text", " ".into()),
            ("identifier", "f".into()),
        ];
        if !self.generics.is_empty() {
            pairs.push(("text", "<".into()));
            for (at, (name, _)) in self.generics.iter().enumerate() {
                if at > 0 {
                    pairs.push(("text", ", ".into()));
                }
                pairs.push(("genericParameter", (*name).into()));
            }
            pairs.push(("text", ">".into()));
        }
        pairs.push(("text", "(".into()));
        for (at, (name, ty)) in self.params.iter().enumerate() {
            if at > 0 {
                pairs.push(("text", ", ".into()));
            }
            pairs.push(("externalParam", "_".into()));
            pairs.push(("text", " ".into()));
            pairs.push(("internalParam", (*name).into()));
            pairs.push(("text", ": ".into()));
            // A type is plain text, which is how DocC writes a compound one.
            pairs.push(("text", (*ty).into()));
        }
        pairs.push(("text", ")".into()));
        if self.asynchronous {
            pairs.push(("text", " ".into()));
            pairs.push(("keyword", "async".into()));
        }
        if let Some(returns) = self.returns {
            pairs.push(("text", format!(" -> {returns}")));
        }
        let bounds: Vec<String> = self
            .generics
            .iter()
            .filter_map(|(name, bound)| bound.map(|b| format!("{name} : {b}")))
            .collect();
        if !bounds.is_empty() {
            pairs.push(("text", " ".into()));
            pairs.push(("keyword", "where".into()));
            pairs.push(("text", format!(" {}", bounds.join(", "))));
        }
        let borrowed: Vec<(&str, &str)> = pairs.iter().map(|(k, t)| (*k, t.as_str())).collect();
        vec![
            lib_module(),
            lib_page(&["f()"], "Function", &tokens(&borrowed)),
        ]
    }
}

/// The rule and severity of each finding of a change.
fn rows(old: &Func, new: &Func) -> Vec<(&'static str, &'static str)> {
    page_findings(&old.pages(), &new.pages())
        .into_iter()
        .map(|f| (f.rule, f.severity.as_str()))
        .collect()
}

fn takes(ty: &'static str) -> Func {
    Func {
        params: vec![("a", ty)],
        ..Func::none()
    }
}

fn gives(ty: &'static str) -> Func {
    Func {
        returns: Some(ty),
        ..Func::none()
    }
}

#[test]
fn a_parameter_that_becomes_optional_is_a_review_row() {
    assert_eq!(
        rows(&takes("Int"), &takes("Int?")),
        [("PARAMETER_TYPE_WIDENED", "review")]
    );
}

#[test]
fn a_parameter_that_loses_its_optional_mark_is_breaking() {
    assert_eq!(
        rows(&takes("Int?"), &takes("Int")),
        [("PARAMETER_TYPE_CHANGED", "breaking")]
    );
}

#[test]
fn an_array_parameter_that_becomes_a_sequence_is_a_review_row() {
    assert_eq!(
        rows(&takes("[Int]"), &takes("some Sequence<Int>")),
        [("PARAMETER_TYPE_WIDENED", "review")]
    );
}

#[test]
fn an_array_parameter_that_becomes_a_sequence_of_another_element_is_breaking() {
    assert_eq!(
        rows(&takes("[Int]"), &takes("some Sequence<String>")),
        [("PARAMETER_TYPE_CHANGED", "breaking")]
    );
    assert_eq!(
        rows(&takes("[Int]"), &takes("[String]")),
        [("PARAMETER_TYPE_CHANGED", "breaking")]
    );
}

#[test]
fn an_existential_parameter_that_becomes_a_bounded_generic_is_a_review_row() {
    let generic = Func {
        generics: vec![("S", Some("Shape"))],
        params: vec![("a", "S")],
        ..Func::none()
    };
    assert_eq!(
        rows(&takes("any Shape"), &generic),
        [("PARAMETER_TYPE_WIDENED", "review")]
    );
}

#[test]
fn an_existential_parameter_that_becomes_a_generic_of_another_bound_is_breaking() {
    let generic = Func {
        generics: vec![("S", Some("Other"))],
        params: vec![("a", "S")],
        ..Func::none()
    };
    assert_eq!(
        rows(&takes("any Shape"), &generic),
        [("PARAMETER_TYPE_CHANGED", "breaking")]
    );
}

#[test]
fn an_existential_parameter_that_becomes_a_generic_shared_with_another_parameter_is_breaking() {
    let generic = Func {
        generics: vec![("S", Some("Shape"))],
        params: vec![("a", "S"), ("b", "S")],
        ..Func::none()
    };
    let old = Func {
        params: vec![("a", "any Shape"), ("b", "any Shape")],
        ..Func::none()
    };
    assert_eq!(
        rows(&old, &generic),
        [
            ("PARAMETER_TYPE_CHANGED", "breaking"),
            ("PARAMETER_TYPE_CHANGED", "breaking")
        ]
    );
}

#[test]
fn a_closure_parameter_that_drops_escaping_gives_no_finding() {
    assert_eq!(
        rows(&takes("@escaping () -> Void"), &takes("() -> Void")),
        []
    );
}

#[test]
fn a_closure_parameter_that_gains_escaping_is_a_review_row() {
    assert_eq!(
        rows(&takes("() -> Void"), &takes("@escaping () -> Void")),
        [("PARAMETER_ESCAPING_ADDED", "review")]
    );
}

#[test]
fn a_closure_parameter_that_changes_type_and_drops_escaping_is_breaking() {
    assert_eq!(
        rows(&takes("@escaping () -> Void"), &takes("(Int) -> Void")),
        [("PARAMETER_TYPE_CHANGED", "breaking")]
    );
}

#[test]
fn a_renamed_generic_parameter_gives_no_finding() {
    let old = Func {
        generics: vec![("T", None)],
        params: vec![("a", "T")],
        ..Func::none()
    };
    let new = Func {
        generics: vec![("Value", None)],
        params: vec![("a", "Value")],
        ..Func::none()
    };
    assert_eq!(rows(&old, &new), []);
}

#[test]
fn a_renamed_generic_parameter_that_also_changes_a_type_is_breaking() {
    let old = Func {
        generics: vec![("T", None)],
        params: vec![("a", "T")],
        ..Func::none()
    };
    let new = Func {
        generics: vec![("Value", None)],
        params: vec![("a", "[Value]")],
        ..Func::none()
    };
    assert_eq!(rows(&old, &new), [("PARAMETER_TYPE_CHANGED", "breaking")]);
}

#[test]
fn a_swapped_pair_of_generic_parameters_is_breaking() {
    let old = Func {
        generics: vec![("A", None), ("B", None)],
        params: vec![("a", "A"), ("b", "B")],
        ..Func::none()
    };
    let new = Func {
        generics: vec![("B", None), ("A", None)],
        params: vec![("a", "A"), ("b", "B")],
        ..Func::none()
    };
    assert_eq!(rows(&old, &new), []);
    let moved = Func {
        generics: vec![("A", None), ("B", None)],
        params: vec![("a", "B"), ("b", "A")],
        ..Func::none()
    };
    assert_eq!(rows(&old, &moved).len(), 2);
}

#[test]
fn a_result_that_becomes_a_concrete_type_of_any_gives_no_finding() {
    assert_eq!(rows(&gives("Any"), &gives("Int")), []);
}

#[test]
fn a_result_that_widens_to_any_is_breaking() {
    assert_eq!(
        rows(&gives("Int"), &gives("Any")),
        [("RETURN_TYPE_CHANGED", "breaking")]
    );
}

#[test]
fn a_result_that_becomes_optional_is_breaking() {
    assert_eq!(
        rows(&gives("Int"), &gives("Int?")),
        [("RETURN_TYPE_CHANGED", "breaking")]
    );
    assert_eq!(rows(&gives("Any"), &gives("Int?")), []);
}

#[test]
fn a_result_that_changes_to_an_unrelated_type_is_breaking() {
    assert_eq!(
        rows(&gives("Int"), &gives("String")),
        [("RETURN_TYPE_CHANGED", "breaking")]
    );
    assert_eq!(
        rows(&gives("any Shape"), &gives("Circle")),
        [("RETURN_TYPE_CHANGED", "breaking")]
    );
}

#[test]
fn a_function_that_stops_being_async_is_a_review_row() {
    let old = Func {
        asynchronous: true,
        ..Func::none()
    };
    assert_eq!(
        rows(&old, &Func::none()),
        [("CALLABLE_ASYNC_REMOVED", "review")]
    );
}

#[test]
fn a_function_that_becomes_async_is_breaking() {
    let new = Func {
        asynchronous: true,
        ..Func::none()
    };
    assert_eq!(rows(&Func::none(), &new), [("API_CHANGED", "breaking")]);
}
