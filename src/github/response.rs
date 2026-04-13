use serde::Deserialize;

#[derive(Deserialize)]
pub struct GraphQLResponse<T> {
    pub data: Option<T>,
    pub errors: Option<Vec<GraphQLError>>,
    pub message: Option<String>,
}

#[derive(Deserialize)]
pub struct GraphQLError {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct ViewerData {
    pub viewer: ViewerPayload,
}

#[derive(Debug, Deserialize)]
pub struct ViewerPayload {
    pub login: String,
}

#[derive(Debug, Deserialize)]
pub struct UserData {
    pub user: UserPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPayload {
    pub login: String,
    pub name: Option<String>,
    pub created_at: String,
    pub organizations: TotalCount,
    pub repositories_contributed_to: TotalCount,
    pub repositories: RepositoryConnection,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContributionsCollection {
    pub total_commit_contributions: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryConnection {
    pub page_info: PageInfo,
    pub nodes: Vec<RepositoryNode>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryNode {
    pub owner: Owner,
    pub name: String,
    pub name_with_owner: String,
    pub url: String,
    pub description: Option<String>,
    pub is_archived: bool,
    pub stargazer_count: u32,
    pub parent: Option<Box<RepositoryNode>>,
    pub is_fork: bool,
    pub fork_count: u32,
    pub primary_language: Option<LanguageName>,
    pub languages: LanguageConnection,
    pub pull_requests: TotalCount,
    pub issues: TotalCount,
}

#[derive(Debug, Deserialize)]
pub struct Owner {
    pub login: String,
}

#[derive(Debug, Deserialize)]
pub struct LanguageName {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct LanguageConnection {
    pub edges: Vec<LanguageEdge>,
}

#[derive(Debug, Deserialize)]
pub struct LanguageEdge {
    pub size: u64,
    pub node: LanguageName,
}

#[derive(Debug, Deserialize)]
pub struct CommitsData {
    pub user: CommitsPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitsPayload {
    pub contributions_collection: ContributionsCollection,
}

#[derive(Debug, Deserialize)]
pub struct SearchData {
    pub search: IssueCount,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueCount {
    pub issue_count: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalCount {
    pub total_count: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}
