use anyhow::Result;
use clap::Parser;
use reqwest::blocking::Client;

mod cli;
mod github;

use cli::Cli;
use github::User;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = Client::new();
    let user = User::fetch(&client, &cli.token)?;

    println!("{}", user);

    Ok(())
}
