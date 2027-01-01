// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-cli/src/main.rs

use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(err) = lucerna_cli::run() {
        eprintln!("error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
