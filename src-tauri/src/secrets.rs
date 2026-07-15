//! Secret storage backed by the OS keyring.
//! Each secret is keyed by the settings key name (e.g. "discord_token").
//! Falls back to None if the keyring is unavailable; callers should then
//! surface a clear "keyring not available" error to the user.

use keyring::Entry;

const SERVICE: &str = "com.mypomodoro.app";

/// Keys that should be routed through the secret store.
pub const SECRET_KEYS: &[&str] = &["discord_token"];

pub fn is_secret(key: &str) -> bool {
    SECRET_KEYS.contains(&key)
}

pub fn get_secret(key: &str) -> Option<String> {
    let entry = Entry::new(SERVICE, key).ok()?;
    match entry.get_password() {
        Ok(pw) => Some(pw),
        Err(keyring::Error::NoEntry) => None,
        Err(e) => {
            eprintln!("[secrets] keyring read failed for {}: {}", key, e);
            None
        }
    }
}

pub fn set_secret(key: &str, value: &str) -> Result<(), String> {
    if value.is_empty() {
        return delete_secret(key);
    }
    let entry = Entry::new(SERVICE, key)
        .map_err(|e| format!("Keyring unavailable: {}", e))?;
    entry
        .set_password(value)
        .map_err(|e| format!("Failed to store secret: {}", e))?;
    Ok(())
}

pub fn delete_secret(key: &str) -> Result<(), String> {
    let entry = Entry::new(SERVICE, key)
        .map_err(|e| format!("Keyring unavailable: {}", e))?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("Failed to delete secret: {}", e)),
    }
}
