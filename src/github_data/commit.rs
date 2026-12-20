use crate::github_data::github_commit_info::GitHubCommitInfo;

pub async fn fetch_latest_commit(
    owner: String,
    repo_name: String,
    default_branch: Option<String>,
) -> Result<GitHubCommitInfo, String> {
    let owner = owner.as_str();
    let repo_name = repo_name.as_str();
    let default_branch = match default_branch {
        Some(branch) => branch,
        None => return Err("Default branch is missing".to_string()),
    };
    let octocrab = octocrab::instance();
    let commit_page = octocrab
        .repos(owner, repo_name)
        .list_commits()
        .sha(default_branch)
        .send()
        .await
        .map_err(|error| error.to_string())?;

    let latest_commit = match commit_page.items.first() {
        Some(commit) => commit,
        None => return Err("No commits for this repo".to_string()),
    };

    let author = match &latest_commit.commit.author {
        Some(author) => author,
        None => return Err("No author for the latest commit".to_string()),
    };

    let latest_commit_author = author.name.clone();

    let latest_commit_date = author.date.clone();

    let latest_commit_date = match latest_commit_date.map(|date| date.to_rfc3339()) {
        Some(date) => date,
        None => return Err("Commit author date is missing".to_string()),
    };

    let latest_commit_sha = latest_commit.sha.clone();

    let latest_commit_description = latest_commit.commit.message.clone();

    let result = GitHubCommitInfo {
        sha: latest_commit_sha,
        author: latest_commit_author,
        description: latest_commit_description,
        date: latest_commit_date,
    };

    Ok(result)
}
