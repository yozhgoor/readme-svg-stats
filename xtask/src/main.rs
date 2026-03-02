use anyhow::Result;
use clap::Parser;
use std::{fs, path::PathBuf};

mod generate;
mod server;

use generate::{generate_cards, generate_files};
use server::serve;

#[derive(Debug, Parser)]
pub struct Cli {
    /// Clean the `target/cards` directory.
    #[arg(short, long)]
    pub clean: bool,
}

fn main() -> Result<()> {
    let path = PathBuf::from("target/cards");
    let cli = Cli::parse();

    if cli.clean && path.exists() {
        let _ = fs::remove_dir_all(&path);
    }

    generate_cards(&path)?;
    generate_files(&path)?;
    serve(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
