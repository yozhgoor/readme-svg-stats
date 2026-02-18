use anyhow::{Result, bail};
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::Deserialize;

const BASE_URL: &str = "https://api.github.com";
const MAX_REPO_PER_PAGE: u32 = 100;

#[derive(Debug)]
pub struct Info {
    pub username: String,
    pub public_repos: u32,
    pub public_gists: u32,
    pub total_stars: u32,
    pub repos: Vec<Repo>,
    pub forks: Vec<Repo>,
    pub archived: Vec<Repo>,
    pub languages: Vec<String>,
}

impl Info {
    pub fn get(
        username: Option<impl AsRef<str>>,
        token: Option<impl AsRef<str>>,
        private: bool,
    ) -> Result<Self> {
        let client = Client::new();
        let token = token.as_ref().map(|x| x.as_ref());

        let (user_url, repos_url_base) = if private {
            (
                format!("{}/user", BASE_URL),
                format!("{}/user/repos?visibility=all", BASE_URL),
            )
        } else {
            let Some(username) = username.as_ref().map(|x| x.as_ref()) else {
                bail!("username is required when `--private` was not provided");
            };

            (
                format!("{}/users/{}", BASE_URL, username),
                format!("{}/users/{}/repos", BASE_URL, username),
            )
        };

        let user: User = get(&client, user_url, token)?;

        let total_repos = if private {
            user.public_repos + user.total_private_repos.unwrap_or(0)
        } else {
            user.public_repos
        };

        let pages = (total_repos as f64 / MAX_REPO_PER_PAGE as f64).ceil() as u32;

        let mut all_repos = Vec::with_capacity(total_repos as usize);
        for page in 1..=pages {
            let mut batch: Vec<Repo> = get(
                &client,
                format!(
                    "{}?per_page={}&page={}",
                    repos_url_base, MAX_REPO_PER_PAGE, page
                ),
                token,
            )?;

            all_repos.append(&mut batch);
        }

        let mut total_stars = 0;
        let mut repos = Vec::new();
        let mut forks = Vec::new();
        let mut archived = Vec::new();
        let mut languages = Vec::new();

        for repo in all_repos.into_iter() {
            total_stars += repo.stargazers_count;
            if let Some(ref lang) = repo.language
                && !languages.contains(lang)
            {
                languages.push(lang.to_string());
            }

            if repo.fork {
                forks.push(repo);
            } else if repo.archived {
                archived.push(repo);
            } else {
                repos.push(repo);
            }
        }

        Ok(Self {
            username: user.login,
            public_repos: user.public_repos,
            public_gists: user.public_gists,
            total_stars,
            repos,
            forks,
            archived,
            languages,
        })
    }
}

impl std::fmt::Display for Info {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        writeln!(f, "Username: {}", self.username)?;
        writeln!(f, "Public repositories: {}", self.public_repos)?;
        writeln!(f, "Public gists: {}", self.public_gists)?;
        writeln!(f, "Total stars: {}", self.total_stars)?;
        writeln!(f, "Repositories:")?;
        for repo in self.repos.iter() {
            writeln!(f, "  - Name: {}", repo.name)?;
            if let Some(desc) = repo.description.as_deref() {
                writeln!(f, "    Description: {}", desc)?;
            }
            writeln!(f, "    Stars: {}", repo.stargazers_count)?;
            writeln!(f, "    Forks: {}", repo.forks_count)?;
            if let Some(lang) = repo.language.as_deref() {
                writeln!(f, "    Language: {}", lang)?;
            }
        }
        writeln!(f, "Forks: {}", self.forks.len())?;
        writeln!(f, "Archived repositories: {}", self.archived.len())?;
        writeln!(f, "Languages:")?;
        for lang in self.languages.iter() {
            writeln!(f, "  {}", lang)?;
        }

        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct User {
    login: String,
    public_repos: u32,
    public_gists: u32,
    total_private_repos: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct Repo {
    pub name: String,
    pub description: Option<String>,
    pub stargazers_count: u32,
    pub forks_count: u32,
    pub language: Option<String>,
    pub fork: bool,
    pub archived: bool,
}

fn get<T: for<'de> Deserialize<'de>>(
    client: &Client,
    url: impl AsRef<str>,
    token: Option<impl AsRef<str>>,
) -> Result<T> {
    let mut request = client
        .get(url.as_ref())
        .header(USER_AGENT, env!("CARGO_PKG_NAME"))
        .header(ACCEPT, "application/vnd.github+json");

    if let Some(t) = token {
        request = request.header(AUTHORIZATION, format!("Bearer {}", t.as_ref()));
    }

    let response = request.send()?;
    let status = response.status();
    if !status.is_success() {
        bail!("HTTP {} for {}", status, url.as_ref());
    }
    let json = response.json()?;

    Ok(json)
}
