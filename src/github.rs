use crate::config::Config;
use anyhow::{Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;

mod query;
mod response;

#[derive(Debug, Deserialize)]
pub struct User {
    pub login: String,
    pub name: Option<String>,
    pub total_stars: u32,
    pub total_commits: u32,
    pub total_prs: u32,
    pub total_issues: u32,
    pub contributed_to: u32,
    pub org_count: u32,
    pub languages: Vec<Language>,
    pub repositories: Vec<Repository>,
}

impl User {
    pub fn fetch(token: Option<&str>, config: &Config) -> Result<Self> {
        let token = token
            .map(|t| t.to_string())
            .or_else(|| std::env::var("API_TOKEN").ok())
            .context("no GitHub token provided, please use `--token` to provide one")?;

        let client = Client::new();
        let login = query::fetch_login(&client, &token)?;
        let user_data = query::fetch_user_and_repositories(&client, &token, login.as_ref())?;
        let user = &user_data.user;

        let total_commits = (config.user.enabled && config.user.show_commits)
            .then(|| query::fetch_total_commits(&client, &token, login.as_ref(), &user.created_at))
            .transpose()?
            .unwrap_or(0);

        let total_prs = (config.user.enabled && config.user.show_prs)
            .then(|| query::fetch_total_prs(&client, &token, login.as_ref()))
            .transpose()?
            .unwrap_or(0);

        let total_issues = (config.user.enabled && config.user.show_issues)
            .then(|| query::fetch_total_issues(&client, &token, login.as_ref()))
            .transpose()?
            .unwrap_or(0);

        let (total_stars, repositories, languages) =
            process_repositories(&user.repositories.nodes, config);

        Ok(User {
            login: user.login.clone(),
            name: user.name.clone(),
            total_stars,
            total_commits,
            total_prs,
            total_issues,
            contributed_to: user.repositories_contributed_to.total_count,
            org_count: user.organizations.total_count,
            languages,
            repositories,
        })
    }
}

fn process_repositories(
    nodes: &[response::RepositoryNode],
    config: &Config,
) -> (u32, Vec<Repository>, Vec<Language>) {
    let include = &config.repos.include;
    let exclude = &config.repos.exclude;
    let by_name: HashMap<&str, &response::RepositoryNode> =
        nodes.iter().map(|r| (r.name.as_str(), r)).collect();

    let mut total_stars = 0;
    let mut language_map: HashMap<String, u64> = HashMap::new();
    let mut repositories = Vec::new();

    for node in nodes {
        total_stars += node.stargazer_count;

        if config.languages.enabled {
            for edge in &node.languages.edges {
                let name = &edge.node.name;
                if !config.languages.exclude.contains(name) {
                    *language_map.entry(name.clone()).or_insert(0) += edge.size;
                }
            }
        }
    }

    let repo_iter: Box<dyn Iterator<Item = &response::RepositoryNode>> = if !include.is_empty() {
        Box::new(include.iter().filter_map(|name| {
            if let Some(node) = by_name.get(name.as_str()) {
                Some(*node)
            } else {
                eprintln!(
                    "warning: repository `{}` listed in configuration file not found on GitHub",
                    name
                );
                None
            }
        }))
    } else if !exclude.is_empty() {
        Box::new(nodes.iter().filter(|node| !exclude.contains(&node.name)))
    } else {
        Box::new(nodes.iter())
    };

    for repo in repo_iter {
        let repo_config = config.repos.resolve(repo.name.as_ref());
        repositories.push(Repository {
            name: repo.name.clone(),
            url: repo.url.clone(),
            description: repo_config
                .show_description
                .then(|| repo.description.clone())
                .flatten(),
            primary_language: repo_config
                .show_language
                .then(|| repo.primary_language.as_ref().map(|l| l.name.clone()))
                .flatten(),
            stars: repo_config.show_stars.then_some(repo.stargazer_count),
            open_prs: repo_config
                .show_prs
                .then_some(repo.pull_requests.total_count),
            open_issues: repo_config.show_issues.then_some(repo.issues.total_count),
            forks: repo_config.show_forks.then_some(repo.fork_count),
            archived: repo.is_archived,
        });
    }

    let languages = language_map
        .into_iter()
        .map(|(name, bytes)| Language { name, bytes })
        .collect();

    (total_stars, repositories, languages)
}

#[derive(Debug, Deserialize)]
pub struct Language {
    pub name: String,
    pub bytes: u64,
}

#[derive(Debug, Deserialize)]
pub struct Repository {
    pub name: String,
    pub url: String,
    pub description: Option<String>,
    pub primary_language: Option<String>,
    pub stars: Option<u32>,
    pub open_prs: Option<u32>,
    pub open_issues: Option<u32>,
    pub forks: Option<u32>,
    pub archived: bool,
}
