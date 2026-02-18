use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about, long_about)]
pub struct Cli {
    /// GitHub username.
    pub username: String,

    /// GitHub API token (optional).
    #[arg(short, long)]
    pub token: Option<String>,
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
