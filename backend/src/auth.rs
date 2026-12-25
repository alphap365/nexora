//! User accounts + cross-device sync state.
//!
//! Accounts live in a single JSON file (`data/accounts.json` by default,
//! override with `NEXORA_DATA_FILE`). Passwords are Argon2-hashed;
//! sessions are opaque bearer tokens (only their SHA-1 hash is stored).
//! Sync state is per-user and intentionally dumb: clients push/merge
//! their whole bookmark list and recent searches; the server stores
//! the latest snapshot verbatim with an `updated_at` stamp.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::RwLock;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SyncState {
    #[serde(default)]
    pub bookmarks: Vec<serde_json::Value>,
    #[serde(default)]
    pub recent_searches: Vec<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct UserRecord {
    username: String,
    password_hash: String,
    created_at: String,
    #[serde(default)]
    sync: SyncState,
}

#[derive(Default, Serialize, Deserialize)]
struct FileData {
    #[serde(default)]
    users: HashMap<String, UserRecord>,
    /// token_hash -> username (lowercase key)
    #[serde(default)]
    sessions: HashMap<String, String>,
}

pub struct Accounts {
    file: PathBuf,
    inner: RwLock<FileData>,
}

#[derive(Debug, PartialEq)]
pub enum AuthError {
    /// (HTTP status, message)
    InvalidInput(&'static str),
    Duplicate,
    BadCredentials,
    Unauthorized,
}

impl AuthError {
    pub fn status(&self) -> u16 {
        match self {
            AuthError::InvalidInput(_) => 400,
            AuthError::Duplicate => 409,
            _ => 401,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            AuthError::InvalidInput(msg) => msg,
            AuthError::Duplicate => "Username already taken",
            AuthError::BadCredentials => "Invalid username or password",
            AuthError::Unauthorized => "Invalid or expired token",
        }
    }
}

fn token_hash(token: &str) -> String {
    Sha1::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn valid_username(username: &str) -> bool {
    (3..=32).contains(&username.chars().count())
        && username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

impl Accounts {
    pub fn load(file: PathBuf) -> Self {
        let data: FileData = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Accounts {
            file,
            inner: RwLock::new(data),
        }
    }

    fn save(&self, data: &FileData) {
        if let Some(parent) = self.file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(data) {
            let _ = std::fs::write(&self.file, text);
        }
    }

    fn issue_token(&self, data: &mut FileData, user_key: &str) -> String {
        let token = new_token();
        data.sessions.insert(token_hash(&token), user_key.to_string());
        token
    }

    pub fn register(&self, username: &str, password: &str) -> Result<String, AuthError> {
        let username = username.trim();
        if !valid_username(username) {
            return Err(AuthError::InvalidInput(
                "Username must be 3-32 characters: letters, digits, '.', '_' or '-'",
            ));
        }
        if password.chars().count() < 8 {
            return Err(AuthError::InvalidInput(
                "Password must be at least 8 characters",
            ));
        }
        let mut salt_bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt_bytes);
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|_| AuthError::InvalidInput("Password hashing failed"))?;
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| AuthError::InvalidInput("Password hashing failed"))?
            .to_string();

        let key = username.to_lowercase();
        let mut data = self.inner.write().unwrap();
        if data.users.contains_key(&key) {
            return Err(AuthError::Duplicate);
        }
        data.users.insert(
            key.clone(),
            UserRecord {
                username: username.to_string(),
                password_hash: hash,
                created_at: nexora_core::store::now_iso(),
                sync: SyncState::default(),
            },
        );
        let token = self.issue_token(&mut data, &key);
        self.save(&data);
        Ok(token)
    }

    pub fn login(&self, username: &str, password: &str) -> Result<String, AuthError> {
        let key = username.trim().to_lowercase();
        let mut data = self.inner.write().unwrap();
        let user = data.users.get(&key).ok_or(AuthError::BadCredentials)?;
        let parsed = PasswordHash::new(&user.password_hash)
            .map_err(|_| AuthError::BadCredentials)?;
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .map_err(|_| AuthError::BadCredentials)?;
        let token = self.issue_token(&mut data, &key);
        self.save(&data);
        Ok(token)
    }

    pub fn username_for_token(&self, token: &str) -> Option<String> {
        let data = self.inner.read().unwrap();
        let key = data.sessions.get(&token_hash(token))?;
        data.users.get(key).map(|u| u.username.clone())
    }

    pub fn logout(&self, token: &str) {
        let mut data = self.inner.write().unwrap();
        if data.sessions.remove(&token_hash(token)).is_some() {
            self.save(&data);
        }
    }

    pub fn created_at(&self, username: &str) -> Option<String> {
        let data = self.inner.read().unwrap();
        data.users
            .get(&username.to_lowercase())
            .map(|u| u.created_at.clone())
    }

    pub fn get_sync(&self, username: &str) -> SyncState {
        let data = self.inner.read().unwrap();
        data.users
            .get(&username.to_lowercase())
            .map(|u| u.sync.clone())
            .unwrap_or_default()
    }

    pub fn put_sync(&self, username: &str, mut sync: SyncState) {
        sync.updated_at = Some(nexora_core::store::now_iso());
        let mut data = self.inner.write().unwrap();
        if let Some(user) = data.users.get_mut(&username.to_lowercase()) {
            user.sync = sync;
            self.save(&data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_accounts() -> (Accounts, PathBuf) {
        let file = std::env::temp_dir().join(format!(
            "nexora-accounts-test-{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&file);
        (Accounts::load(file.clone()), file)
    }

    #[test]
    fn register_login_logout_roundtrip() {
        let (accounts, file) = test_accounts();
        let token = accounts.register("Reader_One", "correct horse").unwrap();
        assert_eq!(token.len(), 64);
        assert_eq!(
            accounts.register("reader_one", "another password"),
            Err(AuthError::Duplicate)
        );
        assert_eq!(
            accounts.login("Reader_One", "wrong password"),
            Err(AuthError::BadCredentials)
        );
        let token2 = accounts.login("reader_one", "correct horse").unwrap();
        assert_eq!(
            accounts.username_for_token(&token2).as_deref(),
            Some("Reader_One")
        );
        accounts.logout(&token2);
        assert!(accounts.username_for_token(&token2).is_none());
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn validation_and_sync_state() {
        let (accounts, file) = test_accounts();
        assert!(matches!(
            accounts.register("ab", "longenough"),
            Err(AuthError::InvalidInput(_))
        ));
        assert!(matches!(
            accounts.register("valid_name", "short"),
            Err(AuthError::InvalidInput(_))
        ));
        accounts.register("valid_name", "longenough").unwrap();
        accounts.put_sync(
            "valid_name",
            SyncState {
                bookmarks: vec![serde_json::json!({"id": "x1"})],
                recent_searches: vec!["climate".into()],
                updated_at: None,
            },
        );
        let sync = accounts.get_sync("valid_name");
        assert_eq!(sync.bookmarks.len(), 1);
        assert_eq!(sync.recent_searches, vec!["climate".to_string()]);
        assert!(sync.updated_at.is_some());
        let _ = std::fs::remove_file(file);
    }
}
