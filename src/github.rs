use anyhow::Result;
use reqwest::blocking::Client;
use std::collections::HashMap;
use std::fmt;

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
    pub fn fetch(client: &Client, token: &str) -> Result<Self> {
        let login = query::fetch_login(client, token)?;
        let user_response = query::fetch_user_and_repositories(client, token, &login)?;
        let user = &user_response.data.user;

        let total_commits = query::fetch_total_commits(client, token, &login, &user.created_at)?;
        let total_prs = query::fetch_total_prs(client, token, &login)?;
        let total_issues = query::fetch_total_issues(client, token, &login)?;

        let repositories = user
            .repositories
            .nodes
            .iter()
            .map(|r| Repository {
                name: r.name.clone(),
                url: r.url.clone(),
                description: r.description.clone(),
                primary_language: r.primary_language.as_ref().map(|l| l.name.clone()),
                stars: r.stargazer_count,
                open_prs: r.pull_requests.total_count,
                open_issues: r.issues.total_count,
                forks: r.fork_count,
                archived: r.is_archived,
            })
            .collect();

        let mut language_map: HashMap<String, u64> = HashMap::new();
        for repo in &user.repositories.nodes {
            for edge in &repo.languages.edges {
                *language_map.entry(edge.node.name.clone()).or_insert(0) += edge.size;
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

impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        writeln!(f, "Login: {}", self.login)?;
        if let Some(name) = self.name.as_deref() {
            writeln!(f, "Name: {}", name)?;
        }
        writeln!(f, "Total stars: {}", self.total_stars)?;
        writeln!(f, "Total commits: {}", self.total_commits)?;
        writeln!(f, "Total pull requests: {}", self.total_prs)?;
        writeln!(f, "Total issues: {}", self.total_issues)?;
        writeln!(f, "Contributed to: {}", self.contributed_to)?;
        writeln!(f, "Total organizations: {}", self.org_count)?;

        writeln!(f, "Languages:")?;
        for lang in self.languages.iter() {
            writeln!(f, "    - {} ({})", lang.name, lang.bytes)?;
        }
        writeln!(f, "Repositories")?;
        for repo in self.repositories.iter() {
            if repo.archived {
                writeln!(f, "    - Name: {} (archived)", repo.name)?;
            } else {
                writeln!(f, "    - Name: {}", repo.name)?;
            }
            writeln!(f, "      URL: {}", repo.url)?;
            if let Some(desc) = repo.description.as_deref() {
                writeln!(f, "      Description: {}", desc)?;
            }
            if let Some(lang) = repo.primary_language.as_deref() {
                writeln!(f, "      Language: {}", lang)?;
            }
            writeln!(f, "      Stars: {}", repo.stars)?;
            writeln!(f, "      Open pull requests: {}", repo.open_prs)?;
            writeln!(f, "      Open issues: {}", repo.open_issues)?;
            writeln!(f, "      Forks: {}", repo.forks)?;
        }

        Ok(())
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
    pub stars: u32,
    pub open_prs: u32,
    pub open_issues: u32,
    pub forks: u32,
    pub archived: bool,
}
