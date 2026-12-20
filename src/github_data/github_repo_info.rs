#[derive(Debug, Clone)]
pub struct GitHubRepoInfo {
    pub default_branch: Option<String>,
    pub forks_count: Option<u32>,
    pub issue_count: Option<u32>,
    pub size_kb: Option<u32>,
    pub last_update: Option<String>,
}
