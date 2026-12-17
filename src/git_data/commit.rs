use git2::Repository;

pub fn get_last_commit_oid_description(repo: &Repository)-> Result<(String, String), git2::Error> {
    let head = repo.head()?;
    
    let last_commit = head.peel_to_commit()?;
    let commit_oid = last_commit.id().to_string();
    let description = last_commit.summary().unwrap().to_string();

    Ok((commit_oid, description))
}