use anyhow::Result;
use serde::Deserialize;
use std::{collections::HashMap, fs, path::Path};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub user: UserConfig,
    pub languages: LanguagesConfig,
    pub repos: ReposConfig,
}

impl Config {
    pub fn get(path: Option<&Path>) -> Result<Self> {
        let config = if let Some(p) = path {
            let content = fs::read_to_string(p)?;
            toml::from_str(&content)?
        } else {
            Self::default()
        };

        Ok(config)
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct UserConfig {
    pub enabled: bool,
    pub display_user_name: bool,
    pub show_stars: bool,
    pub show_contributed_to: bool,
    pub show_issues: bool,
    pub show_commits: bool,
    pub show_prs: bool,
    pub show_organizations: bool,
}

impl UserConfig {
    pub fn has_visible_stats(&self) -> bool {
        self.show_stars
            || self.show_issues
            || self.show_commits
            || self.show_prs
            || self.show_contributed_to
            || self.show_organizations
    }
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            display_user_name: false,
            show_stars: true,
            show_contributed_to: true,
            show_issues: true,
            show_commits: true,
            show_prs: true,
            show_organizations: true,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LanguagesConfig {
    pub enabled: bool,
    pub exclude: Vec<String>,
}

impl Default for LanguagesConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            exclude: Vec::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ReposConfig {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub show_description: bool,
    pub show_language: bool,
    pub show_stars: bool,
    pub show_forks: bool,
    pub show_prs: bool,
    pub show_issues: bool,
    pub fork_display: bool,
    pub overrides: HashMap<String, RepoOverride>,
}

impl Default for ReposConfig {
    fn default() -> Self {
        Self {
            include: Vec::new(),
            exclude: Vec::new(),
            show_description: true,
            show_language: true,
            show_stars: true,
            show_forks: true,
            show_prs: true,
            show_issues: true,
            fork_display: false,
            overrides: HashMap::new(),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RepoOverride {
    pub show_description: Option<bool>,
    pub show_language: Option<bool>,
    pub show_stars: Option<bool>,
    pub show_forks: Option<bool>,
    pub show_prs: Option<bool>,
    pub show_issues: Option<bool>,
    pub fork_display: Option<bool>,
}

#[derive(Debug)]
pub struct ResolvedRepoConfig {
    pub show_description: bool,
    pub show_language: bool,
    pub show_stars: bool,
    pub show_forks: bool,
    pub show_prs: bool,
    pub show_issues: bool,
    pub fork_display: bool,
}

impl ReposConfig {
    pub fn resolve(&self, repo_name: &str) -> ResolvedRepoConfig {
        let o = self.overrides.get(repo_name);
        ResolvedRepoConfig {
            show_description: o
                .and_then(|r| r.show_description)
                .unwrap_or(self.show_description),
            show_language: o
                .and_then(|r| r.show_language)
                .unwrap_or(self.show_language),
            show_stars: o.and_then(|r| r.show_stars).unwrap_or(self.show_stars),
            show_forks: o.and_then(|r| r.show_forks).unwrap_or(self.show_forks),
            show_prs: o.and_then(|r| r.show_prs).unwrap_or(self.show_prs),
            show_issues: o.and_then(|r| r.show_issues).unwrap_or(self.show_issues),
            fork_display: o.and_then(|r| r.fork_display).unwrap_or(self.fork_display),
        }
    }
}
