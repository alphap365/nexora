//! Local persistence for the desktop app: bookmarks, recent searches,
//! the signed-in session, and the last-seen top story id — small JSON
//! files under the platform config directory (`nexora-desktop/`).

use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct AuthFile {
    pub token: String,
    pub username: String,
    pub base_url: String,
}

pub fn config_dir() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|_| PathBuf::from("."));
    let dir = base.join("nexora-desktop");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn load_json<T: serde::de::DeserializeOwned>(file: &str) -> Option<T> {
    let text = std::fs::read_to_string(config_dir().join(file)).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_json<T: serde::Serialize>(file: &str, value: &T) {
    if let Ok(text) = serde_json::to_string_pretty(value) {
        let _ = std::fs::write(config_dir().join(file), text);
    }
}
