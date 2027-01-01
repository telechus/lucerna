// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-cli/src/lib.rs

pub mod cli;
pub mod sink;

pub use cli::{Cli, CliError, run};
