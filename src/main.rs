use anyhow::Result;
use clap::Parser;

mod cli;
mod github;

use cli::Cli;
use github::Info;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let info = Info::get(cli.username, cli.token, cli.private)?;

    println!("{}", info);

    Ok(())
}
