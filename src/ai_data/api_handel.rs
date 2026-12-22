use keyring::{Entry, Error as KeyringError};

const SERVICE: &str = "project-lens";
const ACCOUNT: &str = "openrouter";

fn get_entry() -> Result<Entry, String> {
    Entry::new(SERVICE, ACCOUNT).map_err(|e| format!("Failed to access credential store: {e}")) //debug mode
}

pub fn save_api_key(api_key: &str) -> Result<(), String> {
    if api_key.trim().is_empty() {
        return Err("API key cannot be empty.".to_string());
    }

    let entry = get_entry()?;

    entry
        .set_password(api_key)
        .map_err(|e| format!("Failed to save API key: {e}")) //debug mode
}

pub fn get_api_key() -> Result<Option<String>, String> {
    let entry = get_entry()?;

    match entry.get_password() {
        Ok(api_key) => Ok(Some(api_key)),
        Err(KeyringError::NoEntry) => Ok(None),
        Err(e) => Err(format!("Failed to retrieve API key: {e}")), //debug mode
    }
}

pub fn delete_api_key() -> Result<(), String> {
    let entry = get_entry()?;

    match entry.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
        Err(e) => Err(format!("Failed to delete API key: {e}")), //debug mode
    }
}
