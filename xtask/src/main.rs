use anyhow::Result;
use clap::Parser;
use std::{fs, path::PathBuf};

mod generate;
mod resources;
mod server;

use generate::{generate_cards, generate_files};
use resources::fetch_resources;
use server::serve;

#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    subcommands: Subcommands,
}

#[derive(clap::Subcommand, Debug)]
enum Subcommands {
    /// Update `src/resource.rs`.
    Resources,
    /// Serve the preview at `localhost:8080`.
    Serve {
        /// Clean the `target/cards` directory.
        #[arg(short, long)]
        clean: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.subcommands {
        Subcommands::Resources => fetch_resources(),
        Subcommands::Serve { clean } => {
            let path = PathBuf::from("target/cards");

            if clean && path.exists() {
                let _ = fs::remove_dir_all(&path);
            }

            generate_cards(&path)?;
            generate_files(&path)?;
            serve(&path)
        }
    }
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
