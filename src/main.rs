use anyhow::Result;

mod card;
mod cli;
mod config;
mod generate;
mod github;

use cli::Cli;
use config::Config;
use generate::generate_cards;
use github::User;

fn main() -> Result<()> {
    let cli = Cli::new();
    let config = Config::get(&cli.config)?;
    let user = User::fetch(&cli.token, &config)?;

    generate_cards(&cli.out_dir, &user, &config)
}
