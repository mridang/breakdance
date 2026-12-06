# Contributing to breakdance

Thanks for taking the time to look. breakdance detects breaking API
changes by reading the HTML documentation each language's own tool
writes, and the bar for contributions is "the change is correct, the
change is tested, and the test suite stays green".

## Quickstart

A reproducible toolchain is pinned via [devbox](https://www.jetify.com/devbox).
Drop into the dev shell, then run the full test and lint gate:

```sh
devbox shell
cargo test --workspace
cargo clippy --all-targets -- -D warnings
cargo fmt --all
```

If you don't use devbox, the toolchain is pinned in `rust-toolchain.toml`
(currently Rust 1.95). The MSRV floor declared in `Cargo.toml` is 1.85,
the first release with the 2024 edition — bump it only after verifying
the new floor against the direct dependency set.

If your dev environment needs a custom linker (cross-compilation,
non-system clang, mold/lld, etc.), override it via `~/.cargo/config.toml`
rather than the in-repo `.cargo/config.toml`; the in-repo file is kept
free of host-specific paths so checkouts work for everyone.

> **macOS + nix gotcha:** if a build fails with `can't find crate for`
> a proc-macro crate, your `cc` is resolving to a nix clang wrapper that
> emits proc-macro dylibs without an `LC_UUID` load command, which dyld
> refuses to `dlopen`. Force Apple's linker:
> `RUSTFLAGS="-C linker=/usr/bin/cc" cargo build`.

## Security advisories

The audit job reads advisory ignores from `.cargo/audit.toml`. breakdance
currently ignores nothing — the file holds an empty `ignore` list. If a
transitive advisory ever has to be accepted in-band, add the RUSTSEC id
there with a comment explaining why, rather than masking it silently.

## Project layout

```
crates/
  breakdance/   The tool. A single crate with the library and the
                `breakdance` binary: per-language HTML readers, the
                shared snapshot model, the IR store and the rules.
```

`Cargo.toml` declares a virtual workspace; the single member crate has
its own manifest and version, with shared metadata inherited from
`[workspace.package]`. The workspace is set up so additional crates can
be added under `crates/` later without restructuring.

## Running tests

```sh
cargo test --workspace        # the default gate
cargo test -p breakdance      # the breakdance crate only
cargo test --test java        # one language's integration tests
```

## Where things live

- **Language readers** live in `crates/breakdance/src/languages/<lang>/`:
  the HTML page reader, the conversion into the shared snapshot, and the
  language's own rules.
- **The shared model and rules** live in `src/model/`, `src/base/` and
  `src/ir/`; the reporters in `src/reporters/`.
- **Unit tests** mirror the source file (`foo.rs` → `foo.test.rs`).
  Integration tests live in `tests/<lang>/`, with real tool output under
  `tests/fixtures/` and labelled benchmarks under `tests/benchmarks/`.
- **New behaviour** comes with a test that fails without it.

## Commit messages

This repo uses [Conventional Commits](https://www.conventionalcommits.org/).
Keep the subject line under 72 characters, written in the imperative
mood, and prefixed by the change type:

```
feat(java): report checked exceptions added to a public method
fix(typescript): treat removing implements from a class as safe
docs(readme): document the sarif reporter
refactor(ir): extract the pairing key into its own module
test(rust): cover a trait method added with a default
chore(deps): bump scraper to 0.30
```

The body, if present, should explain the "why" rather than restate the
diff. Reference issues with `Closes #N` / `Refs #N` in a trailer.

## Pull requests

- One logical change per PR. If you find an unrelated issue while
  working on a fix, file it separately rather than folding it in.
- `cargo test --workspace` and `cargo clippy --all-targets -- -D warnings`
  must pass. CI runs both.
- Update `README.md` if you change a command's observable behaviour or
  its options.
