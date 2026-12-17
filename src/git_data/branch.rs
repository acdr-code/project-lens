use std::path::PathBuf;
use git2::{Repository};

pub fn get_current_branch(path: &PathBuf) -> Result<String, git2::Error> {

    let repo = match Repository::open(path) {
        Ok(repo) => repo,
        Err(error) => {
            println!("Error while opening Repo: {}", error);
            return Err(error);
        }
    };
    
    let head = repo.head()?;
    
    let current_branch_name = head.shorthand().map(String::from);

    let current_branch_name = match current_branch_name {
        Some(name) => name,
        None => "Detached Head".to_string()
    };

    Ok(current_branch_name)
}