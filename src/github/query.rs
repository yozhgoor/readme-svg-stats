use anyhow::{Context, Result};
use chrono::{Datelike, Utc};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::response::{CommitsResponse, SearchResponse, UserResponse, ViewerResponse};

const GITHUB_GRAPHQL_URL: &str = "https://api.github.com/graphql";

#[derive(Serialize)]
struct GraphQLRequest<'a> {
    query: &'a str,
    variables: Value,
}

fn run_query<T: for<'de> serde::Deserialize<'de>>(
    client: &Client,
    token: &str,
    query: &str,
    variables: Value,
) -> Result<T> {
    let body = GraphQLRequest { query, variables };

    let response: GraphQLResponse<T> = client
        .post(GITHUB_GRAPHQL_URL)
        .bearer_auth(token)
        .header("User-Agent", env!("CARGO_PKG_NAME"))
        .json(&body)
        .send()
        .context("failed to send request to GitHub GraphQL API")?
        .json()
        .context("failed to deserialize GitHub GraphQL response")?;

    if let Some(errors) = response.errors {
        let msg = errors
            .into_iter()
            .map(|e| e.message)
            .collect::<Vec<_>>()
            .join("; ");
        anyhow::bail!("GitHub GraphQL error: {}", msg);
    }

    Ok(response.data)
}

const VIEWER_QUERY: &str = r#"
    query {
        viewer {
            login
        }
    }
"#;

pub(super) fn fetch_login(client: &Client, token: &str) -> Result<String> {
    let response: ViewerResponse = run_query(client, token, VIEWER_QUERY, json!({}))?;
    Ok(response.data.viewer.login)
}

const USER_QUERY: &str = r#"
    query($login: String!, $cursor: String) {
        user(login: $login) {
            login
            name
            createdAt
            organizations(first: 100) {
                totalCount
            }
            repositoriesContributedTo(first: 1, contributionTypes: [COMMIT, PULL_REQUEST, REPOSITORY]) {
                totalCount
            }
            repositories(
                first: 100,
                after: $cursor,
                ownerAffiliations: [OWNER],
                orderBy: { field: CREATED_AT, direction: DESC }
            ) {
                pageInfo {
                    hasNextPage
                    endCursor
                }
                nodes {
                    name
                    url
                    description
                    isArchived
                    stargazerCount
                    forkCount
                    primaryLanguage {
                        name
                    }
                    languages(first: 10, orderBy: { field: SIZE, direction: DESC }) {
                        edges {
                            size
                            node {
                                name
                            }
                        }
                    }
                    pullRequests(states: [OPEN]) {
                        totalCount
                    }
                    issues(states: [OPEN]) {
                        totalCount
                    }
                }
            }
        }
    }
"#;

#[derive(Deserialize)]
struct GraphQLResponse<T> {
    data: T,
    errors: Option<Vec<GraphQLError>>,
}

#[derive(Deserialize)]
struct GraphQLError {
    message: String,
}

pub(super) fn fetch_user_and_repositories(
    client: &Client,
    token: &str,
    login: &str,
) -> Result<UserResponse> {
    let mut response: UserResponse = run_query(
        client,
        token,
        USER_QUERY,
        json!({ "login": login, "cursor": null }),
    )?;

    while response.data.user.repositories.page_info.has_next_page {
        let cursor = response.data.user.repositories.page_info.end_cursor.clone();
        let next: UserResponse = run_query(
            client,
            token,
            USER_QUERY,
            json!({ "login": login, "cursor": cursor }),
        )?;
        response
            .data
            .user
            .repositories
            .nodes
            .extend(next.data.user.repositories.nodes);
        response.data.user.repositories.page_info = next.data.user.repositories.page_info;
    }

    Ok(response)
}

const COMMITS_QUERY: &str = r#"
    query($login: String!, $from: DateTime!, $to: DateTime!) {
        user(login: $login) {
            contributionsCollection(from: $from, to: $to) {
                totalCommitContributions
            }
        }
    }
"#;

pub(super) fn fetch_total_commits(
    client: &Client,
    token: &str,
    login: &str,
    created_at: &str,
) -> Result<u32> {
    let start_year = created_at
        .get(..4)
        .and_then(|y| y.parse::<i32>().ok())
        .context("Failed to parse account creation year")?;
    let current_year = Utc::now().year();

    (start_year..=current_year).try_fold(0u32, |acc, year| {
        let from = format!("{}-01-01T00:00:00Z", year);
        let to = format!("{}-12-31T23:59:59Z", year);
        let response: CommitsResponse = run_query(
            client,
            token,
            COMMITS_QUERY,
            json!({ "login": login, "from": from, "to": to }),
        )?;
        Ok(acc
            + response
                .data
                .user
                .contributions_collection
                .total_commit_contributions)
    })
}

const SEARCH_QUERY: &str = r#"
    query($query: String!) {
        search(query: $query, type: ISSUE, first: 1) {
            issueCount
        }
    }
"#;

pub(super) fn fetch_total_prs(client: &Client, token: &str, login: &str) -> Result<u32> {
    let response: SearchResponse = run_query(
        client,
        token,
        SEARCH_QUERY,
        json!({ "query": format!("is:pr author:{}", login) }),
    )?;
    Ok(response.data.search.issue_count)
}

pub(super) fn fetch_total_issues(client: &Client, token: &str, login: &str) -> Result<u32> {
    let response: SearchResponse = run_query(
        client,
        token,
        SEARCH_QUERY,
        json!({ "query": format!("is:issue author:{}", login) }),
    )?;
    Ok(response.data.search.issue_count)
}
