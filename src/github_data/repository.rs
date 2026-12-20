use crate::github_data::github_repo_info::GitHubRepoInfo;

pub fn detect_username_reponame(url: String) -> Result<(String, String), String> {
    let str_url = url.as_str();
    let parts: Vec<&str> = str_url.split('/').filter(|part| !part.is_empty()).collect();

    if parts.get(0) != Some(&"https:") || parts.get(1) != Some(&"github.com") || parts.len() != 4 {
        return Err("Invalid GitHub URL".to_string());
    };

    let owner = parts.get(2);
    let repo_name = parts.get(3);

    let owner = match owner {
        Some(owner) => owner,
        None => return Err("Invalid Github URL".to_string()),
    };

    let repo_name = match repo_name {
        Some(repo_name) => repo_name,
        None => return Err("Invalid Github URL".to_string()),
    };

    let owner = owner.to_string();
    let repo_name = repo_name.to_string();

    Ok((owner, repo_name))
}

pub async fn fetch_repo_info(owner: String, repo_name: String) -> octocrab::Result<GitHubRepoInfo> {
    let owner = owner.as_str();
    let repo_name = repo_name.as_str();
    let octocrab = octocrab::instance();

    let repo = octocrab.repos(owner, repo_name).get().await?;

    let default_branch = repo.default_branch;
    let forks_count = repo.forks_count;
    let issue_count = repo.open_issues_count;
    let size = repo.size;
    let last_update = repo.updated_at.map(|date| date.to_rfc3339());

    let result = GitHubRepoInfo {
        default_branch,
        forks_count,
        issue_count,
        size_kb: size,
        last_update,
    };

    Ok(result)
}
