#[derive(Clone)]
pub struct ProjectEntry {
    pub name: String,
    pub path: std::path::PathBuf,
    pub repo_url: String,
    pub test_path: Option<std::path::PathBuf>,
}
