use super::*;

const PAGE: &str = r#"{"schema_version":1,"language":"rust","package":"first",
"source":{"tool":"t","tool_version":null,"format_version":null},"unresolved":[],
"symbols":[SYMBOLS]}"#;

/// A snapshot holding the crate `dprint_plugin_mago` and, when asked, one function of it that
/// the documentation places in `src/lib.rs`.
fn snapshot(dir: &Path, name: &str, with_function: bool) -> PathBuf {
    let symbol = |id: &str, kind: &str, rest: &str| {
        format!(
            r#"{{"id":"{id}","kind":"{kind}","name":"{id}","visibility":"public","modifiers":[],
"type_params":[],"supertypes":[],"internal":false,"annotations":[],"ext":{{}}{rest}}}"#
        )
    };
    let function = symbol(
        "dprint_plugin_mago::format",
        "function",
        r#","location":{"file":"src/lib.rs","line":3}"#,
    );
    let symbols = if with_function {
        function
    } else {
        String::new()
    };
    let out = dir.join(name);
    fs::write(&out, PAGE.replace("SYMBOLS", &symbols)).unwrap();
    out
}

/// Checks a removal against `list` and returns the file the finding reports.
fn reported(name: &str, list: Option<&str>, extra: &[&str]) -> serde_json::Value {
    found(name, list, None, extra)["file"].clone()
}

/// Checks a removal against `list`, and the old revision against `base` when it is given, and
/// returns the finding.
fn found(name: &str, list: Option<&str>, base: Option<&str>, extra: &[&str]) -> serde_json::Value {
    let dir = scratch(name);
    let db = dir.join("store.db");
    import("rust", &snapshot(&dir, "old.json", true), &db);
    import("rust", &snapshot(&dir, "new.json", false), &db);
    let (old, new) = (
        format!("{}#1", path_str(&db)),
        format!("{}#2", path_str(&db)),
    );
    let mut args = vec![
        "ir",
        "check",
        &old,
        &new,
        "--language",
        "rust",
        "--format",
        "json",
    ];
    let files = dir.join("files.txt");
    let files_arg = path_str(&files);
    if let Some(list) = list {
        fs::write(&files, list).unwrap();
        args.extend(["--repo-files", &files_arg]);
    }
    let base_file = dir.join("base.txt");
    let base_arg = path_str(&base_file);
    if let Some(base) = base {
        fs::write(&base_file, base).unwrap();
        args.extend(["--repo-files-base", &base_arg]);
    }
    args.extend(extra);
    let o = run(&args);
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    let findings: serde_json::Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(findings.as_array().unwrap().len(), 1, "{findings}");
    findings[0].clone()
}

const CRATES: &str = "src/mago/src/lib.rs\nsrc/rumdl/src/lib.rs\n";

#[test]
fn a_finding_names_the_listed_file_of_its_crate() {
    let file = reported("repo-files", Some(CRATES), &[]);
    assert_eq!(file, "src/mago/src/lib.rs");
}

#[test]
fn a_finding_names_no_file_when_none_is_listed() {
    let file = reported("repo-files-none", Some("README.md\n"), &[]);
    assert!(file.is_null(), "{file}");
}

#[test]
fn without_a_list_the_path_is_the_documented_one() {
    assert_eq!(reported("repo-files-absent", None, &[]), "src/lib.rs");
}

#[test]
fn a_source_root_is_not_joined_onto_a_listed_file() {
    let file = reported(
        "repo-files-root",
        Some(CRATES),
        &["--source-root", "src/mago"],
    );
    assert_eq!(file, "src/mago/src/lib.rs");
}

#[test]
fn a_list_that_cannot_be_read_is_a_usage_failure() {
    let dir = scratch("repo-files-unreadable");
    let db = dir.join("store.db");
    import("go", &fixture("go"), &db);
    let side = format!("{}#1", path_str(&db));
    let missing = path_str(&dir.join("absent.txt"));
    let o = run(&[
        "ir",
        "check",
        &side,
        &side,
        "--language",
        "go",
        "--repo-files",
        &missing,
    ]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("reading"), "{}", stderr(&o));
}

#[test]
fn a_removed_symbol_is_placed_in_the_listed_file_of_the_old_revision() {
    let finding = found("repo-files-base", Some("README.md\n"), Some(CRATES), &[]);
    assert_eq!(finding["file"], "src/mago/src/lib.rs");
    assert_eq!(finding["side"], "base");
}

#[test]
fn a_removed_symbol_with_no_listed_file_keeps_the_base_side() {
    let finding = found("repo-files-no-side", Some("README.md\n"), None, &[]);
    assert!(finding["file"].is_null());
    assert_eq!(finding["side"], "base");
}

/// Checks a removal with the github reporter against the head `list` and the `base` list, and
/// returns the annotation printed.
fn annotation(name: &str, list: &str, base: &str) -> String {
    let dir = scratch(name);
    let db = dir.join("store.db");
    import("rust", &snapshot(&dir, "old.json", true), &db);
    import("rust", &snapshot(&dir, "new.json", false), &db);
    let (old, new) = (
        format!("{}#1", path_str(&db)),
        format!("{}#2", path_str(&db)),
    );
    let (head_list, base_list) = (dir.join("files.txt"), dir.join("base.txt"));
    fs::write(&head_list, list).unwrap();
    fs::write(&base_list, base).unwrap();
    let o = run(&[
        "ir",
        "check",
        &old,
        &new,
        "--language",
        "rust",
        "--reporter",
        "github",
        "--repo-files",
        &path_str(&head_list),
        "--repo-files-base",
        &path_str(&base_list),
    ]);
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    stdout(&o)
}

#[test]
fn an_annotation_of_a_removed_symbol_names_the_file_the_head_still_has_without_a_line() {
    let out = annotation("repo-files-annotate-kept", CRATES, CRATES);
    assert!(out.contains("file=src/mago/src/lib.rs"), "{out}");
    assert!(!out.contains("line="), "{out}");
}

#[test]
fn an_annotation_of_a_removed_symbol_names_the_deleted_file_without_a_line() {
    let out = annotation("repo-files-annotate-gone", "README.md\n", CRATES);
    assert!(out.contains("file=src/mago/src/lib.rs"), "{out}");
    assert!(!out.contains("line="), "{out}");
}
