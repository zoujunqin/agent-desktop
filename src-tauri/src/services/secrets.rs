use keyring::Entry;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

const SERVICE: &str = "com.agentdesktop.app";
const USER_ACCESS: &str = "access_token";
const USER_REFRESH: &str = "refresh_token";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
}

fn entry(user: &str) -> AppResult<Entry> {
    Entry::new(SERVICE, user).map_err(|e| AppError::Secrets(format!("keyring {user} entry: {e}")))
}

pub fn save_tokens(tokens: &TokenPair) -> AppResult<()> {
    entry(USER_ACCESS)?
        .set_password(&tokens.access_token)
        .map_err(|e| AppError::Secrets(format!("set access: {e}")))?;
    entry(USER_REFRESH)?
        .set_password(&tokens.refresh_token)
        .map_err(|e| AppError::Secrets(format!("set refresh: {e}")))?;
    tracing::info!(
        "secrets: tokens saved (access redacted: {})",
        crate::redact(&tokens.access_token)
    );
    Ok(())
}

pub fn load_tokens() -> AppResult<Option<TokenPair>> {
    let access_token = match entry(USER_ACCESS)?.get_password() {
        Ok(v) => v,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(e) => return Err(AppError::Secrets(format!("get access: {e}"))),
    };
    let refresh_token = match entry(USER_REFRESH)?.get_password() {
        Ok(v) => v,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(e) => return Err(AppError::Secrets(format!("get refresh: {e}"))),
    };
    Ok(Some(TokenPair {
        access_token,
        refresh_token,
    }))
}

pub fn clear_tokens() -> AppResult<()> {
    for user in [USER_ACCESS, USER_REFRESH] {
        match entry(user)?.delete_credential() {
            Ok(()) => {}
            Err(keyring::Error::NoEntry) => {}
            Err(e) => return Err(AppError::Secrets(format!("delete {user}: {e}"))),
        }
    }
    tracing::info!("secrets: tokens cleared");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_clear_roundtrip() {
        if std::env::var("AGENT_DESKTOP_KEYRING_TEST").is_err() {
            eprintln!(
                "skipping keyring test (set AGENT_DESKTOP_KEYRING_TEST=1 to enable against real OS keychain)"
            );
            return;
        }

        let tokens = TokenPair {
            access_token: "test_access_aaa".to_string(),
            refresh_token: "test_refresh_bbb".to_string(),
        };
        save_tokens(&tokens).expect("save");
        let loaded = load_tokens().expect("load").expect("present");
        assert_eq!(loaded.access_token, tokens.access_token);
        assert_eq!(loaded.refresh_token, tokens.refresh_token);
        clear_tokens().expect("clear");
        assert!(load_tokens().expect("load").is_none());
    }
}
