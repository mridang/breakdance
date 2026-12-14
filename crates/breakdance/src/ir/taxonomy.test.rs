use super::*;

#[test]
fn there_are_thirty_four_codes_and_each_has_a_distinct_word() {
    let mut words: Vec<&str> = Code::ALL.iter().map(|code| code.as_str()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), 34);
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
