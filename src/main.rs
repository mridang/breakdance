//! Command-line entry point: reads the subcommand and hands it to the super-ast library.

use std::{env, process::ExitCode};
use super_ast::commands::{USAGE, run_check, run_import, run_verify};
use super_ast::ir;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("import") => run_import(&args[1..]).map(|()| false),
        Some("check") => run_check(&args[1..]),
        Some("verify") => run_verify(&args[1..]),
        Some("ir") => ir::cli::run(&args[1..]),
        _ => Err(anyhow::anyhow!("{USAGE}")),
    };
    match result {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}
