/// Keyring wrapper for storing API keys and other secrets.
pub fn get_secret(key: &str) -> Result<Option<String>, String> {
    let entry = keyring::Entry::new("com.assistant.app", key).map_err(|e| e.to_string())?;
    match entry.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn set_secret(key: &str, value: &str) -> Result<(), String> {
    let entry = keyring::Entry::new("com.assistant.app", key).map_err(|e| e.to_string())?;
    entry.set_password(value).map_err(|e| e.to_string())
}
