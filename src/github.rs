use crate::config::Config;
use anyhow::Result;
use reqwest::blocking::Client;
use std::collections::HashMap;

mod query;
mod response;

#[derive(Debug)]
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
    pub fn fetch(token: &str, config: &Config) -> Result<Self> {
        let client = Client::new();
        let login = query::fetch_login(&client, token)?;
        let user_response = query::fetch_user_and_repositories(&client, token, &login)?;
        let user = &user_response.data.user;

        let total_commits = if config.user.enabled && config.user.show_commits {
            query::fetch_total_commits(&client, token, &login, &user.created_at)?
        } else {
            0
        };
        let total_prs = if config.user.enabled && config.user.show_prs {
            query::fetch_total_prs(&client, token, &login)?
        } else {
            0
        };
        let total_issues = if config.user.enabled && config.user.show_issues {
            query::fetch_total_issues(&client, token, &login)?
        } else {
            0
        };

        let include = &config.repos.include;
        let fetched_names: HashMap<&str, _> = user
            .repositories
            .nodes
            .iter()
            .map(|r| (r.name.as_str(), r))
            .collect();

        if !include.is_empty() {
            for name in include {
                if !fetched_names.contains_key(name.as_str()) {
                    eprintln!(
                        "warning: repository `{}` listed in configuration file was not found on GitHub",
                        name
                    );
                }
            }
        }

        let repo_nodes: Vec<_> = if include.is_empty() {
            user.repositories.nodes.iter().collect()
        } else {
            include
                .iter()
                .filter_map(|name| fetched_names.get(name.as_str()).copied())
                .collect()
        };

        let repositories = repo_nodes
            .iter()
            .map(|r| {
                let resolved = config.repos.resolve(&r.name);
                Repository {
                    name: r.name.clone(),
                    url: r.url.clone(),
                    description: if resolved.show_description {
                        r.description.clone()
                    } else {
                        None
                    },
                    primary_language: if resolved.show_language {
                        r.primary_language.as_ref().map(|l| l.name.clone())
                    } else {
                        None
                    },
                    stars: if resolved.show_stars {
                        Some(r.stargazer_count)
                    } else {
                        None
                    },
                    open_prs: if resolved.show_prs {
                        Some(r.pull_requests.total_count)
                    } else {
                        None
                    },
                    open_issues: if resolved.show_issues {
                        Some(r.issues.total_count)
                    } else {
                        None
                    },
                    forks: if resolved.show_forks {
                        Some(r.fork_count)
                    } else {
                        None
                    },
                    archived: r.is_archived,
                }
            })
            .collect();

        let mut language_map: HashMap<String, u64> = HashMap::new();
        if config.languages.enabled {
            let excluded = &config.languages.exclude;
            for repo in &user.repositories.nodes {
                for edge in &repo.languages.edges {
                    let name = &edge.node.name;
                    if !excluded.contains(name) {
                        *language_map.entry(name.clone()).or_insert(0) += edge.size;
                    }
                }
            }
        }
        let languages = language_map
            .into_iter()
            .map(|(name, bytes)| Language { name, bytes })
            .collect();

        let total_stars = user
            .repositories
            .nodes
            .iter()
            .map(|r| r.stargazer_count)
            .sum();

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

#[derive(Debug)]
pub struct Language {
    pub name: String,
    pub bytes: u64,
}

#[derive(Debug)]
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
