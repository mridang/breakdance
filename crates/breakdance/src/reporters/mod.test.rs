use super::*;
use crate::check::report::Finding as LeakFinding;
use crate::ir::rule::{Finding as IrFinding, Origin, Severity};
use crate::ir::taxonomy::{Code, Facts};
use std::cell::RefCell;

/// Findings and renderings shared by the reporter tests.
pub(crate) struct Fixture;

impl Fixture {
    /// A dependency leak, as the leakdemo fixture reports it.
    pub(crate) fn dependency_leak() -> LeakFinding {
        LeakFinding {
            rule: "dependency_leak".into(),
            symbol: "demo.lib.Client#headers()".into(),
            exposed: "dep.Headers".into(),
            origin: "external".into(),
            path: vec!["demo.lib.Client#headers()".into(), "dep.Headers".into()],
            hint: Some("allow_external = [\"dep.*\"]".into()),
            file: None,
            line: None,
            facts: {
                let mut facts = Facts::new(Code::DependencyExposed, "method", "headers");
                facts.after = Some("dep.Headers".into());
                facts
            },
        }
    }

    /// An internal leak, which has no allow hint.
    pub(crate) fn internal_leak() -> LeakFinding {
        LeakFinding {
            rule: "internal_leak".into(),
            symbol: "demo.lib.Client#peek()".into(),
            exposed: "demo.lib.Internals".into(),
            origin: "internal".into(),
            path: vec!["demo.lib.Client#peek()".into(), "demo.lib.Internals".into()],
            hint: None,
            file: None,
            line: None,
            facts: {
                let mut facts = Facts::new(Code::InternalExposed, "method", "peek");
                facts.after = Some("demo.lib.Internals".into());
                facts
            },
        }
    }

    /// An internal leak whose public symbol is declared at `file` and `line`.
    pub(crate) fn located_leak(file: &str, line: Option<u32>) -> LeakFinding {
        LeakFinding {
            file: Some(file.into()),
            line,
            ..Fixture::internal_leak()
        }
    }

    /// A breaking change at `file` and `line`.
    pub(crate) fn breaking(file: Option<&str>, line: Option<i64>) -> IrFinding {
        IrFinding {
            rule: "OBJECT_DECLARATION_REMOVED",
            severity: Severity::Breaking,
            symbol: "p.f".into(),
            file: file.map(str::to_string),
            line,
            side: file.map(|_| Origin::Head),
            message: "public Function p.f was removed".into(),
            facts: Facts::new(Code::DeclarationRemoved, "function", "f"),
        }
    }

    /// A review finding with no location.
    pub(crate) fn review() -> IrFinding {
        IrFinding {
            rule: "SIGNATURE_CHANGED",
            severity: Severity::Review,
            symbol: "p.g".into(),
            file: None,
            line: None,
            side: None,
            message: "public Function p.g changed its parameters".into(),
            facts: Facts::new(Code::DeclarationRemoved, "function", "f"),
        }
    }
}

/// Renders reports through a reporter, keeping the bytes the reporter writes.
pub(crate) struct Capture;

impl Capture {
    /// The text a reporter writes for `report`.
    pub(crate) fn render(reporter: &dyn Reporter, report: &Report) -> String {
        let bytes = RefCell::new(Vec::new());
        reporter
            .render(report, &mut Sink(&bytes))
            .expect("the reporter renders");
        String::from_utf8(bytes.into_inner()).expect("the output is UTF-8")
    }
}

/// A `Write` that appends to a buffer the caller can read back.
struct Sink<'a>(&'a RefCell<Vec<u8>>);

impl Write for Sink<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The reporter kind and destination of each selected entry.
fn selected(reporters: &Reporters) -> Vec<(Kind, Destination)> {
    reporters
        .entries
        .iter()
        .map(|entry| (entry.kind, entry.destination.clone()))
        .collect()
}

fn stdout(kind: Kind) -> (Kind, Destination) {
    (kind, Destination::Stdout)
}

fn file(kind: Kind, path: &str) -> (Kind, Destination) {
    (kind, Destination::File(PathBuf::from(path)))
}

#[test]
fn each_bare_name_takes_its_default_destination() {
    let names = ["console", "sarif", "github", "json"];
    let defaults: Vec<_> = names
        .iter()
        .map(|name| selected(&Reporters::parse(&[name.to_string()]).unwrap()))
        .collect();
    assert_eq!(
        defaults,
        vec![
            vec![stdout(Kind::Console)],
            vec![file(Kind::Sarif, "breakdance.sarif")],
            vec![stdout(Kind::Github)],
            vec![stdout(Kind::Json)],
        ]
    );
}

#[test]
fn a_dash_path_means_stdout_and_a_path_names_the_file() {
    let dash = Reporters::parse(&["sarif:-".to_string()]).unwrap();
    let path = Reporters::parse(&["sarif:build/api.sarif".to_string()]).unwrap();
    assert_eq!(selected(&dash), vec![stdout(Kind::Sarif)]);
    assert_eq!(selected(&path), vec![file(Kind::Sarif, "build/api.sarif")]);
}

#[test]
fn a_comma_list_in_one_value_selects_several_reporters_in_order() {
    let list = Reporters::parse(&["console,sarif:build/api.sarif".to_string()]).unwrap();
    assert_eq!(
        selected(&list),
        vec![stdout(Kind::Console), file(Kind::Sarif, "build/api.sarif")]
    );
}

#[test]
fn repeated_values_select_several_reporters_in_order() {
    let repeated =
        Reporters::parse(&["console".to_string(), "sarif:results.sarif".to_string()]).unwrap();
    assert_eq!(
        selected(&repeated),
        vec![stdout(Kind::Console), file(Kind::Sarif, "results.sarif")]
    );
}

#[test]
fn an_unknown_name_is_refused_with_the_valid_names() {
    let message = Reporters::parse(&["nope".to_string()])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(
        message,
        "unknown reporter nope; expected one of console, sarif, github, json"
    );
}

#[test]
fn a_colon_without_a_path_is_refused() {
    let message = Reporters::parse(&["sarif:".to_string()])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(
        message,
        "sarif needs a path after the colon, such as sarif:<path>"
    );
}

#[test]
fn two_reporters_on_stdout_are_refused() {
    let message = Reporters::parse(&["console,json".to_string()])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(
        message,
        "only one reporter may write to stdout, but console and json do; give the others a path"
    );
}

#[test]
fn github_may_share_stdout_with_console() {
    let shared = Reporters::parse(&["console,github".to_string()]).unwrap();
    assert_eq!(
        selected(&shared),
        vec![stdout(Kind::Console), stdout(Kind::Github)]
    );
}

#[test]
fn github_may_not_share_stdout_with_another_reporter() {
    let message = Reporters::parse(&["json,github".to_string()])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(
        message,
        "github may share stdout only with console; give the other reporters a path"
    );
}

#[test]
fn two_writers_of_one_file_are_refused() {
    let message = Reporters::parse(&["sarif:a.sarif,json:a.sarif".to_string()])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(message, "two reporters write to a.sarif");
}

#[test]
fn one_reporter_listed_twice_for_one_destination_is_refused() {
    let message = Reporters::parse(&["github,github".to_string()])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(message, "github is listed twice for the same destination");
}

#[test]
fn no_flag_selects_the_console_reporter() {
    let none = Reporters::select(None, &[]).unwrap();
    assert_eq!(selected(&none), vec![stdout(Kind::Console)]);
}

#[test]
fn format_text_is_the_console_reporter_and_format_json_is_the_json_reporter() {
    let text = Reporters::select(Some("text"), &[]).unwrap();
    let json = Reporters::select(Some("json"), &[]).unwrap();
    assert_eq!(selected(&text), vec![stdout(Kind::Console)]);
    assert_eq!(selected(&json), vec![stdout(Kind::Json)]);
}

#[test]
fn format_and_reporter_together_are_refused() {
    let message = Reporters::select(Some("json"), &["console".to_string()])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(
        message,
        "--format and --reporter cannot be combined; use --reporter only"
    );
}

#[test]
fn an_unknown_format_is_refused() {
    let message = Reporters::select(Some("xml"), &[])
        .err()
        .expect("refused")
        .to_string();
    assert_eq!(message, "unknown format xml; expected text or json");
}

#[test]
fn a_report_turns_leaks_into_errors_without_a_location() {
    let report = Report::check(vec![(
        "a.json".to_string(),
        vec![Fixture::dependency_leak()],
    )]);
    assert_eq!(
        report.issues,
        vec![Issue {
            rule: "dependency_leak".into(),
            level: Level::Error,
            message: "The public method headers now exposes dep.Headers from a dependency. Its \
                changes can break your users. Path: demo.lib.Client#headers() -> dep.Headers; \
                allow it with: allow_external = [\"dep.*\"]"
                .into(),
            symbol: "demo.lib.Client#headers()".into(),
            file: None,
            line: None,
            side: None,
            facts: Some(Fixture::dependency_leak().facts),
        }]
    );
}

#[test]
fn a_report_maps_breaking_to_error_and_review_to_warning() {
    let report = Report::ir(vec![
        Fixture::breaking(Some("client.go"), Some(12)),
        Fixture::review(),
    ]);
    let levels: Vec<Level> = report.issues.iter().map(|issue| issue.level).collect();
    assert_eq!(levels, vec![Level::Error, Level::Warning]);
    assert_eq!(report.issues[0].file.as_deref(), Some("client.go"));
    assert_eq!(report.issues[0].line, Some(12));
}

#[test]
fn a_located_leak_gives_its_issue_the_file_and_line() {
    let report = Report::check(vec![(
        "a.json".to_string(),
        vec![Fixture::located_leak("lib/client.go", Some(4))],
    )]);
    assert_eq!(report.issues[0].file.as_deref(), Some("lib/client.go"));
    assert_eq!(report.issues[0].line, Some(4));
}

#[test]
fn a_rooted_ir_report_prefixes_the_issues_and_the_findings() {
    let report = Report::ir(vec![
        Fixture::breaking(Some("./client.go"), Some(12)),
        Fixture::review(),
    ])
    .rooted(&SourceRoot::new(Some("pkg/lib")));
    let files: Vec<Option<&str>> = report.issues.iter().map(|i| i.file.as_deref()).collect();
    assert_eq!(files, [Some("pkg/lib/client.go"), None]);
    let Native::Ir(findings) = &report.native else {
        panic!("an ir report keeps ir findings");
    };
    assert_eq!(findings[0].file.as_deref(), Some("pkg/lib/client.go"));
    assert_eq!(findings[1].file, None);
}

#[test]
fn a_rooted_check_report_prefixes_the_issues_and_the_leaks() {
    let report = Report::check(vec![(
        "a.json".to_string(),
        vec![
            Fixture::located_leak("client.go", None),
            Fixture::internal_leak(),
        ],
    )])
    .rooted(&SourceRoot::new(Some("lib")));
    let files: Vec<Option<&str>> = report.issues.iter().map(|i| i.file.as_deref()).collect();
    assert_eq!(files, [Some("lib/client.go"), None]);
    let Native::Check(results) = &report.native else {
        panic!("a check report keeps leak findings");
    };
    assert_eq!(results[0].1[0].file.as_deref(), Some("lib/client.go"));
    assert_eq!(results[0].1[1].file, None);
}

#[test]
fn a_report_without_a_root_is_unchanged() {
    let report = Report::ir(vec![Fixture::breaking(Some("./client.go"), Some(12))])
        .rooted(&SourceRoot::new(None));
    assert_eq!(report.issues[0].file.as_deref(), Some("./client.go"));
}

#[test]
fn a_destination_creates_missing_parent_directories() {
    let root = std::env::temp_dir().join(format!("breakdance-reporters-{}", std::process::id()));
    let target = root.join("nested").join("out.txt");
    let report = Report::ir(vec![Fixture::breaking(None, None)]);
    let destination = Destination::File(target.clone());
    destination
        .write(&console::Console, &report)
        .expect("the file is written");
    let written = fs::read_to_string(&target).expect("the file exists");
    fs::remove_dir_all(&root).expect("the scratch directory is removed");
    assert_eq!(
        written,
        "breaking\tOBJECT_DECLARATION_REMOVED\t-\tpublic Function p.f was removed\n"
    );
}

/// A finding located in the old snapshot, as a removed symbol is.
fn removed(file: &str, line: i64) -> IrFinding {
    IrFinding {
        side: Some(Origin::Base),
        ..Fixture::breaking(Some(file), Some(line))
    }
}

fn located(report: &Report) -> Vec<(Option<&str>, Option<i64>)> {
    report
        .issues
        .iter()
        .map(|issue| (issue.file.as_deref(), issue.line))
        .collect()
}

#[test]
fn an_issue_of_the_base_keeps_a_head_file_but_never_its_line() {
    let head = RepoFiles::parse("src/a.go\n");
    let report = Report::ir(vec![removed("src/a.go", 9)]).annotatable(Some(&head));
    assert_eq!(located(&report), [(Some("src/a.go"), None)]);
}

#[test]
fn an_issue_of_the_base_loses_a_file_the_head_does_not_have() {
    let head = RepoFiles::parse("src/a.go\n");
    let report = Report::ir(vec![removed("src/gone.go", 9)]).annotatable(Some(&head));
    assert_eq!(located(&report), [(None, None)]);
}

#[test]
fn an_issue_of_the_base_has_no_location_without_a_head_list() {
    let report = Report::ir(vec![removed("src/a.go", 9)]).annotatable(None);
    assert_eq!(located(&report), [(None, None)]);
}

#[test]
fn an_issue_of_the_head_keeps_its_file_and_line() {
    let head = RepoFiles::parse("src/a.go\n");
    let report =
        Report::ir(vec![Fixture::breaking(Some("src/b.go"), Some(4))]).annotatable(Some(&head));
    assert_eq!(located(&report), [(Some("src/b.go"), Some(4))]);
}

#[test]
fn the_findings_of_the_command_keep_a_base_location() {
    let head = RepoFiles::parse("src/a.go\n");
    let report = Report::ir(vec![removed("src/gone.go", 9)]).annotatable(Some(&head));
    let Native::Ir(findings) = &report.native else {
        panic!("an ir report keeps ir findings");
    };
    assert_eq!(findings[0].file.as_deref(), Some("src/gone.go"));
    assert_eq!(findings[0].line, Some(9));
}
