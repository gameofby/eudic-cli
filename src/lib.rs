mod auth;
mod cli;
mod client;
mod commands;
mod config;

use std::io::{self, Write};

use anyhow::Result;

pub use cli::Cli;

/// Execute one parsed Eudic command and write its JSON response to stdout.
pub fn run(cli: Cli) -> Result<()> {
    let (command, language) = cli.into_parts();
    let response = commands::execute(command, language)?;

    if let Some(response) = response {
        let mut stdout = io::stdout().lock();
        serde_json::to_writer_pretty(&mut stdout, &response)?;
        writeln!(stdout)?;
    }

    Ok(())
}
