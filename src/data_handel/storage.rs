use crate::data_handel::entry::ProjectEntry;
use std::fs;

pub fn write_config(write_content: &str, project_name: &str) -> std::io::Result<()> {
    fs::write(project_name, write_content)
}

pub fn load_config() -> std::io::Result<Vec<ProjectEntry>> {
    let entries = fs::read_dir("projects")?;
    let mut projects = Vec::new();

    for i in entries {
        let i = i?;
        let path = i.path();

        if path.extension().is_some_and(|ext| ext == "conf") {
            let content = fs::read_to_string(&path)?;
            let mut lines = content.lines();

            let project_name = path.file_stem();
            let project_path = lines.next();
            let repo_url = lines.next();

            let Some(project_path) = project_path else {
                continue;
            };

            let Some(repo_url) = repo_url else {
                continue;
            };

            let Some(project_name) = project_name else {
                continue;
            };

            let project_test_path = lines
                .next()
                .filter(|path| !path.trim().is_empty())
                .map(std::path::PathBuf::from);

            let project_path = std::path::PathBuf::from(project_path);
            let repo_url = repo_url.to_string();
            let Some(project_name) = project_name.to_str() else {
                continue;
            };
            let project_name = project_name.to_string();

            let project = ProjectEntry {
                name: project_name,
                path: project_path,
                repo_url: repo_url,
                test_path: project_test_path,
            };

            projects.push(project);
        }
    }

    Ok(projects)
}
