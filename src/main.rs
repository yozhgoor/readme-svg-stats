use anyhow::{Context, Result};
use clap::Parser;
use reqwest::blocking::Client;
use std::{fs, path::Path};

mod card;
mod cli;
mod github;

use cli::Cli;
use github::User;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = Client::new();
    let user = User::fetch(&client, &cli.token)?;

    let out_dir = Path::new("target/cards");
    fs::create_dir_all(out_dir).context("failed to create target/cards directory")?;

    let user_card = card::render_user_card(&user);
    fs::write(out_dir.join("user.svg"), &user_card).context("failed to write `user.svg`")?;

    let languages_card = card::render_language_card(&user);
    fs::write(out_dir.join("languages.svg"), &languages_card)
        .context("failed to write `language.svg`")?;

    for repo in &user.repositories {
        let repo_card = card::render_repo_card(repo);
        let filename = format!("{}.svg", repo.name);
        fs::write(out_dir.join(&filename), &repo_card)
            .context(format!("failed to write {}", filename))?;
    }

    println!(
        "Generated cards for {} in {}",
        user.name.as_deref().unwrap_or(&user.login),
        out_dir.display(),
    );

    println!("{}", user);

    Ok(())
}
