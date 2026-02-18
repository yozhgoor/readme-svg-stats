use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about, long_about)]
pub struct Cli {
    /// GitHub username.
    ///
    /// Optional if `--private` is provided, as the authenticated user's profile will be used.
    #[arg(required_unless_present = "private")]
    pub username: Option<String>,

    /// GitHub personal access token.
    ///
    /// The token is optional but if not provided, the rate is limited to 60 requests per hour.
    #[arg(short, long)]
    pub token: Option<String>,

    /// Include private repositories in the stats.
    ///
    /// Requires a token with the `repo` scope.
    #[arg(long, requires = "token")]
    pub private: bool,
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
