use std::collections::HashMap;
use std::error::Error;
use std::io;

#[derive(Debug, Clone)]
pub struct LanguageInfo {
    pub name: String,
    pub bytes: i64,
    pub percentage: f64,
}

fn parse_repo_url(repo_url: &str) -> Result<(String, String), io::Error> {
    let url = repo_url.trim().trim_end_matches('/');

    let url = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "Invalid GitHub repository URL")
        })?;

    let (host, path) = url.split_once('/').ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Repository URL is missing owner and name",
        )
    })?;

    if host != "github.com" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "URL must point to github.com",
        ));
    }

    let mut parts = path.split('/');

    let owner = parts.next().unwrap_or("");
    let repo = parts.next().unwrap_or("").trim_end_matches(".git");

    if owner.is_empty() || repo.is_empty() || parts.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid repository URL format",
        ));
    }

    Ok((owner.to_string(), repo.to_string()))
}

pub async fn get_language_info(
    project_repolink: &str,
) -> Result<HashMap<String, i64>, Box<dyn Error + Send + Sync>> {
    let (owner, repo) = parse_repo_url(project_repolink)?;

    let languages = octocrab::instance()
        .repos(owner, repo)
        .list_languages()
        .await?;

    Ok(languages)
}

use crate::data_handel::entry::ProjectEntry;

pub async fn get_all_language_info(
    projects: &[ProjectEntry],
) -> Result<Vec<LanguageInfo>, Box<dyn Error + Send + Sync>> {
    let mut language_totals: HashMap<String, i64> = HashMap::new();

    for project in projects {
        let languages = get_language_info(&project.repo_url).await?;

        for (language, bytes) in languages {
            let total = language_totals.entry(language).or_insert(0);
            *total = total.saturating_add(bytes);
        }
    }

    let total_bytes: i64 = language_totals
        .values()
        .copied()
        .fold(0, i64::saturating_add);

    if total_bytes == 0 {
        return Ok(Vec::new());
    }

    let mut result: Vec<LanguageInfo> = language_totals
        .into_iter()
        .map(|(name, bytes)| LanguageInfo {
            name,
            bytes,
            percentage: (bytes as f64 / total_bytes as f64) * 100.0,
        })
        .collect();

    result.sort_by(|a, b| b.bytes.cmp(&a.bytes));

    Ok(result)
}
