use super::*;
use crate::model::{Kind, SCHEMA_VERSION, SourceInfo};

fn snapshot(language: &str, package: &str, id: &str, file: &str, linked: bool) -> Snapshot {
    let location = Location {
        file: file.into(),
        line: Some(7),
        linked,
    };
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: language.into(),
        package: package.into(),
        source: SourceInfo {
            tool: "t".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: vec![Symbol {
            location: Some(location),
            ..Symbol::new(id, Kind::Function, "f")
        }],
        unresolved: vec![],
    }
}

fn resolved(files: &str, snapshot: Snapshot, root: Option<&str>) -> Option<(String, Option<u32>)> {
    let resolved = RepoFiles::parse(files).resolve(snapshot, &SourceRoot::new(root));
    let location = resolved.symbols.into_iter().next()?.location?;
    Some((location.file, location.line))
}

const CRATES: &str = "src/alejandra/src/lib.rs\nsrc/mago/src/lib.rs\nsrc/rumdl/src/lib.rs\n\
src/stylua/src/lib.rs\n";

#[test]
fn a_stated_path_resolves_to_the_listed_file_it_ends() {
    let cases = [
        (
            "java",
            "com.example",
            "com.example.Foo",
            "com/example/Foo.java",
            "app/src/main/java/com/example/Foo.java",
        ),
        ("dotnet", "Lib", "Lib.Box", "Box.cs", "src/Lib/Box.cs"),
        (
            "php",
            "acme/box",
            "Acme\\Box",
            "src/Box.php",
            "packages/box/src/Box.php",
        ),
        ("python", "pkg", "pkg.mod.f", "pkg/mod.py", "src/pkg/mod.py"),
        (
            "ruby",
            "x",
            "Outer::Client",
            "lib/outer/client.rb",
            "gem/lib/outer/client.rb",
        ),
        (
            "typescript",
            "@s/a",
            "a.f",
            "src/index.ts",
            "packages/a/src/index.ts",
        ),
        (
            "go",
            "github.com/o/r",
            "github.com/o/r/sub.F",
            "sub/foo.go",
            "go/sub/foo.go",
        ),
        (
            "rust",
            "app",
            "app::f",
            "src/lib.rs",
            "crates/app/src/lib.rs",
        ),
        (
            "swift",
            "M",
            "M.S",
            "Sources/M/S.swift",
            "pkg/Sources/M/S.swift",
        ),
        (
            "dart",
            "x",
            "x.Api",
            "lib/src/api.dart",
            "pkgs/x/lib/src/api.dart",
        ),
    ];
    for (language, package, id, stated, file) in cases {
        let files = format!("README.md\n./{file}\n\nother/{stated}.bak\n");
        assert_eq!(
            resolved(&files, snapshot(language, package, id, stated, false), None),
            Some((file.to_string(), Some(7))),
            "{language}"
        );
    }
}

#[test]
fn several_matches_are_told_apart_by_the_folder_of_the_package() {
    let go = "a/foo/sub/x.go\nb/bar/sub/x.go\n";
    let cases = [
        (
            "rust",
            "alejandra",
            "dprint_plugin_mago::f",
            "src/lib.rs",
            CRATES,
            "src/mago/src/lib.rs",
        ),
        (
            "rust",
            "alejandra",
            "rumdl::f",
            "src/lib.rs",
            CRATES,
            "src/rumdl/src/lib.rs",
        ),
        (
            "python",
            "a, b",
            "my_pkg.mod.f",
            "mod.py",
            "my-pkg/mod.py\nother/mod.py\n",
            "my-pkg/mod.py",
        ),
        (
            "go",
            "github.com/o/bar",
            "x.F",
            "sub/x.go",
            go,
            "b/bar/sub/x.go",
        ),
        (
            "go",
            "github.com/o/foo/v2",
            "x.F",
            "sub/x.go",
            go,
            "a/foo/sub/x.go",
        ),
        (
            "typescript",
            "@s/bar",
            "f",
            "sub/x.go",
            go,
            "b/bar/sub/x.go",
        ),
        (
            "rust",
            "p",
            "my_core::f",
            "src/lib.rs",
            "my-core/src/lib.rs\ncore/src/lib.rs\n",
            "my-core/src/lib.rs",
        ),
    ];
    for (language, package, id, stated, files, file) in cases {
        assert_eq!(
            resolved(files, snapshot(language, package, id, stated, false), None),
            Some((file.to_string(), Some(7))),
            "{id} in {package}"
        );
    }
}

#[test]
fn no_file_is_reported_unless_exactly_one_matches() {
    let cases = [
        ("rust", "p", "other::f", "src/lib.rs", CRATES),
        (
            "rust",
            "p",
            "app::f",
            "src/lib.rs",
            "src/lib.rs\ncrates/x/src/lib.rs\n",
        ),
        (
            "rust",
            "p",
            "mago::f",
            "src/lib.rs",
            "a/mago/src/lib.rs\nb/mago/src/lib.rs\n",
        ),
        (
            "java",
            "com",
            "com.Foo",
            "com/Foo.java",
            "src/main/java/com/Foo.java\nsrc/test/java/com/Foo.java\n",
        ),
        ("php", "p", "A", "Box.php", "src/Toolbox.php\n"),
        ("go", "p", "p.F", "sub/x.go", "x.go\n"),
        ("ruby", "p", "A", "/home/ci/repo/lib/a.rb", "lib/a.rb\n"),
        ("dart", "p", "A", "lib/a.dart", ""),
        ("dotnet", "Lib", "Lib.Box", "Box.cs", "a/Box.cs\nb/Box.cs\n"),
        ("dotnet", "Lib", "Lib.Box", "Box.cs", "src/Lib/Other.cs\n"),
        (
            "python",
            "pkg",
            "pkg.mod.f",
            "pkg/mod.py",
            "src/pkg/mod.py\nvendor/pkg/mod.py\n",
        ),
        (
            "python",
            "pkg",
            "pkg.mod.f",
            "pkg/mod.py",
            "src/other/mod.py\n",
        ),
        (
            "typescript",
            "a",
            "a.f",
            "index.ts",
            "packages/b/index.ts\npackages/c/index.ts\n",
        ),
        ("typescript", "a", "a.f", "index.ts", "packages/a/main.ts\n"),
        (
            "swift",
            "M",
            "M.S",
            "Sources/M/S.swift",
            "a/Sources/M/S.swift\nb/Sources/M/S.swift\n",
        ),
        (
            "swift",
            "M",
            "M.S",
            "Sources/M/S.swift",
            "Sources/N/S.swift\n",
        ),
    ];
    for (language, package, id, stated, files) in cases {
        assert_eq!(
            resolved(files, snapshot(language, package, id, stated, false), None),
            None,
            "{stated} in {files}"
        );
    }
}

#[test]
fn a_path_from_a_source_link_must_be_listed_as_it_stands() {
    let files = "doc.go\nsub/doc.go\n";
    let linked = snapshot("go", "r", "r.F", "doc.go", true);
    assert_eq!(
        resolved(files, linked, None),
        Some(("doc.go".into(), Some(7)))
    );
    let gone = snapshot("go", "r", "r.F", "doc.go", true);
    assert_eq!(resolved("sub/doc.go\n", gone, None), None);
}

#[test]
fn a_source_root_narrows_a_stated_path_and_leaves_a_linked_one() {
    let stated = snapshot("rust", "p", "x::f", "src/lib.rs", false);
    assert_eq!(
        resolved(CRATES, stated, Some("src/mago")),
        Some(("src/mago/src/lib.rs".into(), Some(7)))
    );
    let elsewhere = snapshot("rust", "p", "x::f", "src/lib.rs", false);
    assert_eq!(resolved(CRATES, elsewhere, Some("nowhere")), None);
    let linked = snapshot("go", "r", "r.F", "doc.go", true);
    assert_eq!(
        resolved("doc.go\n", linked, Some("sub")),
        Some(("doc.go".into(), Some(7)))
    );
}

#[test]
fn a_dart_symbol_with_no_source_link_has_no_file_even_when_its_library_is_listed() {
    let mut bare = snapshot("dart", "pkg", "package:pkg/src/a.dart#f", "x", false);
    bare.symbols[0].location = None;
    assert_eq!(resolved("pkgs/x/lib/src/a.dart\n", bare, None), None);
}

#[test]
fn a_go_constant_with_no_source_link_takes_the_only_file_of_its_package_folder() {
    let constant = |language: &str, kind: Kind| {
        let mut bare = snapshot(language, "ex.com/m", "ex.com/m/sub.Version", "x", false);
        bare.symbols[0].location = None;
        bare.symbols[0].kind = kind;
        bare.symbols[0].parent = Some("ex.com/m/sub".into());
        bare
    };
    let one = "sub/a.go\nsub/a_test.go\nother/b.go\n";
    assert_eq!(
        resolved(one, constant("go", Kind::Constant), None),
        Some(("sub/a.go".into(), None))
    );
    assert_eq!(
        resolved(one, constant("go", Kind::Variable), None),
        Some(("sub/a.go".into(), None))
    );
    assert_eq!(
        resolved("mod/sub/a.go\n", constant("go", Kind::Constant), None),
        Some(("mod/sub/a.go".into(), None))
    );
    assert_eq!(
        resolved("sub/a.go\nsub/b.go\n", constant("go", Kind::Constant), None),
        None
    );
    assert_eq!(
        resolved("other/a.go\n", constant("go", Kind::Constant), None),
        None
    );
    assert_eq!(resolved(one, constant("go", Kind::Function), None), None);
    assert_eq!(resolved(one, constant("java", Kind::Constant), None), None);
}

#[test]
fn a_source_link_whose_ref_has_slashes_names_the_listed_file_after_the_ref() {
    let linked = |file: &str| snapshot("dotnet", "Lib", "Lib.Box", file, true);
    let files = "packages/lib/src/Box.cs\nsrc/Box.cs\n";
    assert_eq!(
        resolved(files, linked("php/audit/packages/lib/src/Box.cs"), None),
        Some(("packages/lib/src/Box.cs".into(), Some(7)))
    );
    assert_eq!(
        resolved(files, linked("a/b/c/d/e/packages/lib/src/Box.cs"), None),
        None
    );
    assert_eq!(
        resolved("README.md\n", linked("ref/x/other/Box.cs"), None),
        None
    );
}

#[test]
fn a_path_that_starts_with_the_checkout_folder_names_the_file_without_it() {
    let files = "compute.py\naddons/cloudfront.py\n";
    let top = snapshot(
        "python",
        "my_aws",
        "my_aws.compute.C",
        "my-aws/compute.py",
        false,
    );
    assert_eq!(
        resolved(files, top, None),
        Some(("compute.py".into(), Some(7)))
    );
    let missing = snapshot("python", "my_aws", "my_aws.x.C", "my-aws/other.py", false);
    assert_eq!(resolved(files, missing, None), None);
    let go = snapshot("go", "r", "r.F", "r/compute.py", false);
    assert_eq!(resolved(files, go, None), None);
}

#[test]
fn a_path_that_a_file_ends_with_is_not_read_without_its_first_folder() {
    let files = "src/my-aws/compute.py\ncompute.py\n";
    let both = snapshot("python", "p", "p.compute.C", "my-aws/compute.py", false);
    assert_eq!(
        resolved(files, both, None),
        Some(("src/my-aws/compute.py".into(), Some(7)))
    );
}

#[test]
fn a_rust_symbol_re_exported_from_another_crate_is_matched_in_that_crates_folder() {
    let mut snapshot = snapshot(
        "rust",
        "tornas",
        "tornas::systemd::restart_me",
        "src/systemd.rs",
        false,
    );
    snapshot.symbols[0]
        .ext
        .insert("location_crate".into(), "service".into());
    let files = "crates/service/src/systemd.rs\ncrates/tornas/src/systemd.rs\n";
    assert_eq!(
        resolved(files, snapshot, None),
        Some(("crates/service/src/systemd.rs".to_string(), Some(7)))
    );
}
