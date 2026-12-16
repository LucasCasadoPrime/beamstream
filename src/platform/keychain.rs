//! Secrets in the login keychain, such as AI provider keys: never written to a file of ours.

use security_framework::passwords::{delete_generic_password, get_generic_password, set_generic_password};

/// The keychain item's service; the account names the secret ("anthropic", "openai").
const SERVICE: &str = "Beamstream";

pub fn get(account: &str) -> Option<String> {
    let bytes = get_generic_password(SERVICE, account).ok()?;
    String::from_utf8(bytes).ok().filter(|s| !s.is_empty())
}

pub fn set(account: &str, secret: &str) -> Result<(), String> {
    set_generic_password(SERVICE, account, secret.as_bytes()).map_err(|e| e.to_string())
}

pub fn delete(account: &str) {
    let _ = delete_generic_password(SERVICE, account);
}
