use anyhow::{Context, Result};
use std::{fs, path::Path};

use crate::card;
use crate::config::Config;
use crate::github::User;

pub fn generate_cards(out_dir: &Path, user: &User, config: &Config) -> Result<()> {
    fs::create_dir_all(out_dir).context("failed to create output directory")?;

    if config.user.enabled {
        let user_config = &config.user;
        let all_hidden = !user_config.show_stars
            && !user_config.show_issues
            && !user_config.show_commits
            && !user_config.show_prs
            && !user_config.show_contributed_to
            && !user_config.show_organizations;

        if all_hidden {
            eprintln!(
                "warning: all user card stats are disabled, skipping generation. \
                Consider setting `enabled = false` under `[user]` to silence this warning."
            );
        } else {
            let card = card::render_user_card(user, user_config);
            fs::write(out_dir.join("user.svg"), card).context("failed to write `user.svg`")?;
        }
    }

    if config.languages.enabled {
        if user.languages.is_empty() {
            eprintln!(
                "warning: no languages to display on the language card, skipping generation. \
                If intentional, consider setting `enabled = false` under `[languages]` to silence this warning."
            );
        } else {
            let card = card::render_language_card(&user.languages);
            fs::write(out_dir.join("languages.svg"), card)
                .context("failed to write `languages.svg`")?;
        }
    }

    for repo in &user.repositories {
        let card = card::render_repo_card(repo);
        let filename = format!("{}.svg", repo.name);
        fs::write(out_dir.join(&filename), card)
            .with_context(|| format!("failed to write `{}`", filename))?;
    }

    println!(
        "Generated cards for {} in {}",
        user.name.as_deref().unwrap_or(&user.login),
        out_dir.display(),
    );

    Ok(())
}
