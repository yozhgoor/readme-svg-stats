use crate::config::{Config, ResolvedRepoConfig};
use anyhow::{Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;

mod query;
mod response;

#[derive(Debug, Deserialize)]
pub struct User {
    pub name: String,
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

        let name = if config.user.display_user_name {
            user.name
                .as_deref()
                .unwrap_or_else(|| user.login.as_ref())
                .to_string()
        } else {
            user.login.clone()
        };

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
            process_repositories(&user.repositories.nodes, config, login.as_ref());

        Ok(User {
            name,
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
    user_login: &str,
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
        let repository = if repo.is_fork && !repo_config.fork_display {
            if let Some(parent) = repo.parent.as_ref() {
                Repository::from_node(parent, &repo_config, user_login)
            } else {
                eprintln!(
                    "warning: repository `{}` is marked as fork but missing parent data; using fork stats",
                    repo.name
                );
                Repository::from_node(repo, &repo_config, user_login)
            }
        } else {
            Repository::from_node(repo, &repo_config, user_login)
        };

        repositories.push(repository);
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

impl Repository {
    fn from_node(
        node: &response::RepositoryNode,
        repo_config: &ResolvedRepoConfig,
        user_login: &str,
    ) -> Self {
        let name = if node.owner.login != user_login {
            node.name_with_owner.clone()
        } else {
            node.name.clone()
        };

        Self {
            name,
            url: node.url.clone(),
            description: repo_config
                .show_description
                .then(|| node.description.clone())
                .flatten(),
            primary_language: repo_config
                .show_language
                .then(|| node.primary_language.as_ref().map(|l| l.name.clone()))
                .flatten(),
            stars: repo_config.show_stars.then_some(node.stargazer_count),
            open_prs: repo_config
                .show_prs
                .then_some(node.pull_requests.total_count),
            open_issues: repo_config.show_issues.then_some(node.issues.total_count),
            forks: repo_config.show_forks.then_some(node.fork_count),
            archived: node.is_archived,
        }
    }
}
