//! Blocking HTTP calls to the account/sync backend (reqwest). These run
//! on background threads spawned by the app; results come back through
//! the app's message channel. Reading news never uses this module — the
//! engine is embedded — it exists only for sign-in and sync.

use std::time::Duration;

pub struct AuthOk {
    pub token: String,
    pub username: String,
    pub pulled_bookmarks: Vec<serde_json::Value>,
    pub pulled_recents: Vec<String>,
}

pub fn reqwest_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .expect("reqwest client")
}

/// Register or sign in, then best-effort pull the server sync state.
pub fn authenticate(
    base: &str,
    register: bool,
    username: &str,
    password: &str,
) -> Result<AuthOk, String> {
    let client = reqwest_client();
    let path = if register { "register" } else { "login" };
    let resp = client
        .post(format!("{base}/api/auth/{path}"))
        .json(&serde_json::json!({ "username": username, "password": password }))
        .send()
        .map_err(|e| format!("{path} failed: {e}"))?;
    if !resp.status().is_success() {
        let detail = resp.text().unwrap_or_default();
        return Err(format!("{path} failed: {detail}"));
    }
    let body: serde_json::Value = resp.json().map_err(|e| format!("bad response: {e}"))?;
    let token = body["token"].as_str().unwrap_or_default().to_string();
    let username = body["username"].as_str().unwrap_or_default().to_string();

    let (bookmarks, recents) = client
        .get(format!("{base}/api/sync"))
        .bearer_auth(&token)
        .send()
        .ok()
        .filter(|r| r.status().is_success())
        .and_then(|r| r.json::<serde_json::Value>().ok())
        .map(|v| {
            (
                v["bookmarks"].as_array().cloned().unwrap_or_default(),
                v["recent_searches"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default(),
            )
        })
        .unwrap_or_default();

    Ok(AuthOk {
        token,
        username,
        pulled_bookmarks: bookmarks,
        pulled_recents: recents,
    })
}

/// Push the whole local sync state (bookmarks + recent searches).
pub fn sync_push(base: &str, token: &str, payload: serde_json::Value) -> Result<(), String> {
    reqwest_client()
        .put(format!("{base}/api/sync"))
        .bearer_auth(token)
        .json(&payload)
        .send()
        .map(|_| ())
        .map_err(|e| format!("sync push failed: {e}"))
}

/// Best-effort server-side session invalidation.
pub fn logout(base: &str, token: &str) {
    let _ = reqwest_client()
        .post(format!("{base}/api/auth/logout"))
        .bearer_auth(token)
        .send();
}
