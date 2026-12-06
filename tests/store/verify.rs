use super::*;

#[test]
fn verify_names_the_unrepresented_html_text_of_a_sample() {
    let extra = std::env::temp_dir().join(format!(
        "breakdance-verify-unmapped-{}.html",
        std::process::id()
    ));
    std::fs::write(&extra, "<html><body><p>zz_unmapped_text</p></body></html>").unwrap();
    let o = run(&[
        "verify",
        &path("tests/fixtures/rust/samples/leakdemo-html"),
        extra.to_str().unwrap(),
        "rust",
        "--examples",
        "100",
    ]);
    let out = stdout(&o);
    assert!(out.contains("HTML text nodes unrepresented"), "{out}");
    assert!(
        out.contains("html>body>p  1/1  e.g. \"zz_unmapped_text\""),
        "{out}"
    );
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn verify_reads_a_stored_revision() {
    let db = imported("verify.db");
    let o = run(&["verify", "--db", &db, "--revision", "1"]);
    assert!(
        stdout(&o).starts_with("rust (revision 1)"),
        "{}",
        stdout(&o)
    );
}
