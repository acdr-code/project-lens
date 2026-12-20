#[derive(Debug, Clone)]
pub struct GitHubCommitInfo {
    pub sha: String,
    pub author: String,
    pub description: String,
    pub date: String,
}
