use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(author, version, about, long_about)]
pub struct Cli {
    /// GitHub personal access token.
    ///
    /// If not provided, falls back to the `GITHUB_API_TOKEN` environment variable.
    /// An error will be raised if neither is set.
    #[arg(long)]
    pub token: Option<String>,
    /// Path to the configuration file.
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Path to the generated cards directory.
    #[arg(long, default_value = "cards")]
    pub out_dir: PathBuf,
}

impl Cli {
    pub fn new() -> Self {
        Self::parse()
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
