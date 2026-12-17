use git2::{Repository};


pub fn get_current_branch(repo: &Repository) -> Result<String, git2::Error> {
    let head = repo.head()?;
    
    let current_branch_name = head.shorthand().map(String::from);

    let current_branch_name = match current_branch_name {
        Some(name) => name,
        None => "Detached Head".to_string()
    };

    Ok(current_branch_name)
}

pub fn get_all_branches(repo: &Repository) -> Result<Vec<String>, git2::Error> {
    let branches = repo.branches(None)?;
    let mut all_branches_name = Vec::new();

    for branch_result in branches {
        let (branch_name, _branch_type) = branch_result?;

        let branch_name = branch_name.name()?;

        match branch_name {
            Some(name) => all_branches_name.push(name.to_string()),

            None => continue
        };
    }

    Ok(all_branches_name)
}