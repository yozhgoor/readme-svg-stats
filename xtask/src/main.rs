use anyhow::Result;
use clap::Parser;
use std::{fs, path::PathBuf};

mod generate;
mod resources;
mod server;

use generate::{generate_cards, generate_files, generate_mock_cards};
use resources::fetch_resources;
use server::serve;

#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    subcommands: Subcommands,
}

#[derive(clap::Subcommand, Debug)]
enum Subcommands {
    /// Update `src/card/resource.rs`.
    Resources,
    /// Generate README example cards in `readme-svg-stats/examples`.
    Examples,
    /// Serve the preview at `localhost:8080`.
    Serve {
        /// Clean the `target/cards` directory.
        #[arg(short, long)]
        clean: bool,
        /// Use a mock profile instead of the GitHub API.
        #[arg(short, long)]
        profile: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.subcommands {
        Subcommands::Resources => fetch_resources(),
        Subcommands::Examples => generate_mock_cards("readme", &PathBuf::from("examples")),
        Subcommands::Serve { clean, profile } => {
            let path = match profile.as_deref() {
                Some(name) => PathBuf::from(format!("target/mock/{}", name)),
                None => PathBuf::from("target/cards"),
            };

            if clean && path.exists() {
                fs::remove_dir_all(&path)?;
            }

            match profile {
                Some(name) => generate_mock_cards(name.as_ref(), path.as_ref())?,
                None => generate_cards(path.as_ref())?,
            }

            generate_files(path.as_ref())?;
            serve(path.as_ref())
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
