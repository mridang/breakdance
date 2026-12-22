use super::*;

#[test]
fn there_are_thirty_five_codes_and_each_has_a_distinct_word() {
    let mut words: Vec<&str> = Code::ALL.iter().map(|code| code.as_str()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), 35);
}

#[test]
fn every_code_has_a_sentence_with_every_placeholder_filled() {
    for &code in Code::ALL {
        let mut facts = Facts::new(code, "method", "run");
        facts.owner = Some("Job".into());
        facts.parameter = Some("at".into());
        facts.before = Some("a".into());
        facts.after = Some("b".into());
        let facts = facts.with_modifier("static");

        let sentence = facts.sentence();

        assert!(
            !sentence.is_empty() && !sentence.contains('{'),
            "{}: {sentence}",
            code.as_str()
        );
    }
}

#[test]
fn a_finding_without_a_required_field_names_it() {
    let facts = Facts::new(Code::ParameterTypeChanged, "method", "run");

    assert_eq!(facts.missing(), ["parameter", "before", "after"]);
}

#[test]
fn a_modifier_sets_the_impact_its_table_row_gives() {
    let facts = Facts::new(Code::ModifierAdded, "class", "Job").with_modifier("final");

    assert_eq!(facts.impact, Impact::Implementers);
}

#[test]
fn an_unknown_modifier_still_reads_as_a_sentence() {
    let facts = Facts::new(Code::ModifierRemoved, "function", "f").with_modifier("const");

    assert_eq!(facts.sentence(), "The function f is no longer const.");
}

#[test]
fn a_default_without_a_parameter_names_only_the_symbol() {
    let mut facts = Facts::new(Code::DefaultChanged, "property", "size");
    facts.before = Some("1".into());
    facts.after = Some("2".into());

    assert!(
        facts
            .sentence()
            .starts_with("The default of the property size changed from 1 to 2.")
    );
}

#[test]
fn the_namespace_of_a_dart_id_is_its_library() {
    assert_eq!(
        namespace_of("package:demo/demo.dart#Client"),
        Some("package:demo/demo.dart".to_string())
    );
}

#[test]
fn a_parameter_list_is_not_part_of_the_namespace() {
    assert_eq!(namespace_of("greet(name: Foo.Bar)"), None);
}

#[test]
fn the_namespace_ends_before_the_last_separator() {
    assert_eq!(namespace_of("A\\B\\C"), Some("A\\B".to_string()));
}

#[test]
fn a_passing_change_without_a_parameter_speaks_of_them_all() {
    let mut facts = Facts::new(Code::ParameterPassingChanged, "method", "run");
    facts.before = Some("positional".into());
    facts.after = Some("named".into());

    assert!(facts.missing().is_empty());
    assert!(
        facts
            .sentence()
            .starts_with("The parameters of the method run are now passed as named")
    );
}

/// A return type change with `before` and `after` as its two texts.
fn returns(before: &str, after: &str) -> Facts {
    let mut facts = Facts::new(Code::ReturnTypeChanged, "function", "F");
    facts.before = Some(before.into());
    facts.after = Some(after.into());
    facts
}

#[test]
fn a_return_that_was_none_now_returning_a_value_says_it_returned_nothing_before() {
    assert_eq!(
        returns("(none)", "string").sentence(),
        "The function F now returns string, and returned nothing before. Code that calls it can fail."
    );
}

#[test]
fn a_return_that_was_unit_now_returning_a_value_says_it_returned_nothing_before() {
    assert_eq!(
        returns("()", "string").sentence(),
        "The function F now returns string, and returned nothing before. Code that calls it can fail."
    );
}

#[test]
fn a_return_that_now_returns_none_says_it_no_longer_returns_the_old_type() {
    assert_eq!(
        returns("int", "(none)").sentence(),
        "The function F no longer returns int. Code that uses the result fails."
    );
}

#[test]
fn a_return_that_now_returns_unit_says_it_no_longer_returns_the_old_type() {
    assert_eq!(
        returns("int", "()").sentence(),
        "The function F no longer returns int. Code that uses the result fails."
    );
}

#[test]
fn a_new_parameter_that_breaks_implementers_says_implementations_fail() {
    let mut facts = Facts::new(Code::ParameterAdded, "method", "run");
    facts.parameter = Some("at".into());
    facts.impact = Impact::Implementers;

    assert_eq!(
        facts.sentence(),
        "The method run has a new parameter at. Code that implements or overrides it fails."
    );
}

#[test]
fn a_new_parameter_that_breaks_callers_says_calls_written_for_the_old_signature_can_fail() {
    let mut facts = Facts::new(Code::ParameterAdded, "method", "run");
    facts.parameter = Some("at".into());

    assert_eq!(
        facts.sentence(),
        "The method run has a new parameter at. Calls written for the old signature can fail."
    );
}

#[test]
fn a_field_that_becomes_final_says_writes_fail() {
    let facts = Facts::new(Code::ModifierAdded, "field", "LIMIT").with_modifier("final");

    assert_eq!(
        facts.sentence(),
        "The field LIMIT is now final. Code that writes to it fails."
    );
}

#[test]
fn a_class_that_becomes_final_says_overrides_fail() {
    let facts = Facts::new(Code::ModifierAdded, "class", "Job").with_modifier("final");

    assert_eq!(
        facts.sentence(),
        "The class Job is now final. Code that extends or overrides it fails."
    );
}

#[test]
fn removing_several_parameters_names_them_all() {
    let mut facts = Facts::new(Code::ParameterRemoved, "method", "run");
    facts.parameter = Some("a, b".into());

    assert_eq!(
        facts.sentence(),
        "The parameters a, b of the method run were removed. Calls that pass them fail."
    );
}

#[test]
fn a_typescript_module_name_keeps_its_dots() {
    assert_eq!(namespace_in("typescript", "services/auth.service"), None);
    assert_eq!(
        namespace_in("java", "com.acme.Client"),
        Some("com.acme".to_string())
    );
}

#[test]
fn a_removed_parent_that_needs_review_says_to_review_the_code() {
    let mut facts = Facts::new(Code::ParentRemoved, "class", "Circle");
    facts.before = Some("IShape".into());
    facts.impact = Impact::Implementers;

    assert_eq!(
        facts.sentence(),
        "The class Circle no longer extends or implements IShape. Review code that uses it that way, since it may no longer compile."
    );
}

#[test]
fn a_changed_parent_that_needs_review_says_to_review_the_code() {
    let mut facts = Facts::new(Code::ParentChanged, "class", "Circle");
    facts.before = Some("extends A".into());
    facts.after = Some("implements A".into());
    facts.impact = Impact::Implementers;

    assert_eq!(
        facts.sentence(),
        "The class Circle changed its parent types from extends A to implements A. Review code that uses the old parent."
    );
}

#[test]
fn a_removed_parent_that_breaks_callers_says_the_code_fails() {
    let mut facts = Facts::new(Code::ParentRemoved, "class", "Circle");
    facts.before = Some("IShape".into());

    assert_eq!(
        facts.sentence(),
        "The class Circle no longer extends or implements IShape. Code that uses it that way fails."
    );
}

#[test]
fn a_symbol_named_like_its_kind_is_named_once() {
    let mut added = Facts::new(Code::ParameterAdded, "constructor", "constructor");
    added.parameter = Some("image".into());
    assert_eq!(
        added.sentence(),
        "The constructor has a new parameter image. Calls written for the old signature can fail."
    );
    let mut changed = Facts::new(Code::ParameterTypeChanged, "constructor", "constructor");
    changed.parameter = Some("_options".into());
    changed.before = Some("Options".into());
    changed.after = Some("Record<string, string>".into());
    assert!(
        changed
            .sentence()
            .starts_with("The parameter _options of the constructor changed from Options to")
    );
}

#[test]
fn every_kind_reads_as_words_in_every_language_and_code() {
    let languages = [
        "dart",
        "dotnet",
        "go",
        "java",
        "php",
        "python",
        "ruby",
        "rust",
        "swift",
        "typescript",
    ];
    for kind in crate::model::Kind::ALL {
        let raw = crate::ir::load::model_word(&kind);
        for language in languages {
            let word = kind_word(language, &raw);
            assert!(!word.contains('_') && !word.is_empty(), "{language} {raw}");
            for &code in Code::ALL {
                let mut facts = Facts::new(code, word.clone(), "Run");
                facts.owner = Some("Job".into());
                facts.parameter = Some("p".into());
                facts.modifier = Some("final".into());
                facts.before = Some("Before".into());
                facts.after = Some("After".into());
                let sentence = facts.sentence();
                assert!(!sentence.contains('_'), "{language} {raw}: {sentence}");
                assert!(!sentence.contains("implements implements"), "{sentence}");
            }
        }
    }
}

#[test]
fn a_kind_with_an_underscore_is_said_in_words() {
    let facts = Facts::new(Code::TypeChanged, "type_alias", "Id");
    assert!(
        facts
            .sentence()
            .starts_with("The type of the type alias Id")
    );
    assert_eq!(kind_word("rust", "enum_case"), "variant");
    assert_eq!(kind_word("rust", "type_alias"), "type alias");
}

#[test]
fn base_and_interface_classes_say_what_outside_code_can_no_longer_do() {
    let base = Facts::new(Code::ModifierAdded, "class", "A").with_modifier("base");
    assert_eq!(
        base.sentence(),
        "The class A is now base. Code outside its library that implements it fails."
    );
    let interface = Facts::new(Code::ModifierAdded, "class", "A").with_modifier("interface");
    assert_eq!(
        interface.sentence(),
        "The class A is now interface. Code outside its library that extends it fails."
    );
}

#[test]
fn a_dart_extension_type_is_said_in_words() {
    assert_eq!(kind_word("dart", "other"), "extension type");
    assert_eq!(kind_word("typescript", "other"), "namespace");
}

#[test]
fn an_unsafe_trait_says_that_safe_implementations_fail_and_an_unsafe_function_says_calls_fail() {
    let unsafe_trait = Facts::new(Code::ModifierAdded, "trait", "UT").with_modifier("unsafe");
    assert_eq!(
        unsafe_trait.sentence(),
        "The trait UT is now unsafe. Existing safe implementations of it fail."
    );
    assert_eq!(unsafe_trait.impact, Impact::Implementers);
    let unsafe_fn = Facts::new(Code::ModifierAdded, "function", "read").with_modifier("unsafe");
    assert_eq!(
        unsafe_fn.sentence(),
        "The function read is now unsafe. Safe code can no longer call it."
    );
    assert_eq!(unsafe_fn.impact, Impact::Callers);
}
