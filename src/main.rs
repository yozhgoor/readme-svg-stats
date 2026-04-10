use anyhow::Result;

mod cli;

use cli::Cli;
use readme_svg_stats::{Config, User, generate_cards};

fn main() -> Result<()> {
    let cli = Cli::new();
    let config = Config::get(&cli.config)?;
    let user = User::fetch(&cli.token, &config)?;

    generate_cards(&cli.out_dir, &user, &config)
}
