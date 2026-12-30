//! App state and logic: engine ownership, background refresh +
//! new-story notifications, bookmarks/recents, article opening, and
//! account sync orchestration. Rendering lives in `ui.rs`; HTTP for
//! auth/sync in `net.rs`; local files in `persist.rs`.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nexora_core::models::Article;
use nexora_core::Store;

use crate::net::{self, AuthOk};
use crate::persist::{config_dir, load_json, save_json, AuthFile};

const REFRESH_SECONDS: u64 = 300;

pub(crate) enum Msg {
    ArticleLoaded(Option<Article>),
    AuthDone(Result<AuthOk, String>),
    SyncDone(Result<(), String>),
    NewStory(String),
    Refreshed,
    ImageLoaded(String, eframe::egui::ColorImage),
    ImageFailed(String),
}

pub(crate) struct App {
    pub(crate) store: Arc<Store>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,

    pub(crate) category: String,
    pub(crate) search_text: String,
    pub(crate) query: String,
    pub(crate) selected: Option<Article>,
    pub(crate) loading_article: bool,

    pub(crate) bookmarks: Vec<Article>,
    pub(crate) recents: Vec<String>,

    pub(crate) show_account: bool,
    pub(crate) base_url: String,
    pub(crate) login_user: String,
    pub(crate) login_pass: String,
    pub(crate) auth_user: Option<String>,
    pub(crate) token: Option<String>,
    pub(crate) auth_status: String,
    pub(crate) busy_auth: bool,

    pub(crate) toasts: Vec<(String, Instant)>,

    /// Decoded article images by URL (None = fetch failed, placeholder).
    pub(crate) textures: std::collections::HashMap<String, Option<eframe::egui::TextureHandle>>,
    pending_images: std::collections::HashSet<String>,
}

impl App {
    pub fn new() -> Self {
        let (tx, rx) = channel::<Msg>();
        let store = Arc::new(Store::default());

        // Background engine refresh + new-story detection (also the
        // notification source): refresh, compare the top story id with
        // the persisted last-seen id, notify on change.
        let bg_store = store.clone();
        let bg_tx = tx.clone();
        std::thread::spawn(move || loop {
            bg_store.refresh();
            let (top, ..) = bg_store.query("top", "", 1, 0);
            if let Some(first) = top.first() {
                let file = config_dir().join("last_top_id.txt");
                let last = std::fs::read_to_string(&file).unwrap_or_default();
                let last = last.trim().to_string();
                if !last.is_empty() && last != first.id {
                    let _ = bg_tx.send(Msg::NewStory(format!(
                        "{} — {}",
                        first.source, first.title
                    )));
                    let _ = notify_rust::Notification::new()
                        .summary("Nexora — new story")
                        .body(&first.title)
                        .appname("Nexora")
                        .show();
                }
                if last != first.id {
                    let _ = std::fs::write(&file, &first.id);
                }
            }
            let _ = bg_tx.send(Msg::Refreshed);
            std::thread::sleep(Duration::from_secs(REFRESH_SECONDS));
        });

        let auth_file: Option<AuthFile> = load_json("auth.json");
        App {
            store,
            tx,
            rx,
            category: "top".to_string(),
            search_text: String::new(),
            query: String::new(),
            selected: None,
            loading_article: false,
            bookmarks: load_json("bookmarks.json").unwrap_or_default(),
            recents: load_json("recents.json").unwrap_or_default(),
            show_account: false,
            base_url: auth_file
                .as_ref()
                .map(|a| a.base_url.clone())
                .unwrap_or_else(|| "http://127.0.0.1:8000".to_string()),
            login_user: auth_file
                .as_ref()
                .map(|a| a.username.clone())
                .unwrap_or_default(),
            login_pass: String::new(),
            auth_user: auth_file.as_ref().map(|a| a.username.clone()),
            token: auth_file.map(|a| a.token),
            auth_status: String::new(),
            busy_auth: false,
            toasts: Vec::new(),
            textures: std::collections::HashMap::new(),
            pending_images: std::collections::HashSet::new(),
        }
    }

    /// Texture for an article image URL, fetching + decoding it on a
    /// background thread the first time it is seen (None until ready;
    /// the UI draws a hue placeholder meanwhile, like Android).
    pub(crate) fn image_texture(
        &mut self,
        url: &str,
    ) -> Option<eframe::egui::TextureHandle> {
        if let Some(tex) = self.textures.get(url) {
            return tex.clone();
        }
        if url.is_empty() || self.pending_images.contains(url) {
            return None;
        }
        self.pending_images.insert(url.to_string());
        let url_owned = url.to_string();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let loaded = (|| -> Option<eframe::egui::ColorImage> {
                let resp = net::reqwest_client().get(&url_owned).send().ok()?;
                let bytes = resp.bytes().ok()?;
                let img = image::load_from_memory(&bytes).ok()?;
                let img = img.thumbnail(800, 450);
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                Some(eframe::egui::ColorImage::from_rgba_unmultiplied(
                    [w as usize, h as usize],
                    &rgba.into_raw(),
                ))
            })();
            match loaded {
                Some(ci) => {
                    let _ = tx.send(Msg::ImageLoaded(url_owned, ci));
                }
                None => {
                    let _ = tx.send(Msg::ImageFailed(url_owned));
                }
            }
        });
        None
    }

    pub(crate) fn tx_for_refresh(&self) -> Sender<Msg> {
        self.tx.clone()
    }

    pub(crate) fn persist_bookmarks(&self) {
        save_json("bookmarks.json", &self.bookmarks);
    }

    pub(crate) fn persist_recents(&self) {
        save_json("recents.json", &self.recents);
    }

    pub(crate) fn is_bookmarked(&self, id: &str) -> bool {
        self.bookmarks.iter().any(|a| a.id == id)
    }

    pub(crate) fn toggle_bookmark(&mut self, article: &Article) {
        if self.is_bookmarked(&article.id) {
            self.bookmarks.retain(|a| a.id != article.id);
        } else {
            self.bookmarks.insert(0, article.clone());
        }
        self.persist_bookmarks();
        if self.token.is_some() {
            self.push_sync();
        }
    }

    pub(crate) fn remember_search(&mut self, q: &str) {
        let q = q.trim();
        if q.is_empty() {
            return;
        }
        self.recents.retain(|r| !r.eq_ignore_ascii_case(q));
        self.recents.insert(0, q.to_string());
        self.recents.truncate(5);
        self.persist_recents();
        if self.token.is_some() {
            self.push_sync();
        }
    }

    pub(crate) fn current_feed(&self) -> (Vec<Article>, usize) {
        if self.category == "saved" {
            let needle = self.query.trim().to_lowercase();
            let filtered: Vec<Article> = self
                .bookmarks
                .iter()
                .filter(|a| {
                    needle.is_empty()
                        || a.title.to_lowercase().contains(&needle)
                        || a.summary.to_lowercase().contains(&needle)
                        || a.source.to_lowercase().contains(&needle)
                })
                .cloned()
                .collect();
            let total = filtered.len();
            return (filtered, total);
        }
        let (articles, total, ..) = self.store.query(&self.category, &self.query, 60, 0);
        (articles, total)
    }

    pub(crate) fn open_article(&mut self, id: String) {
        self.loading_article = true;
        self.selected = None;
        let store = self.store.clone();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::ArticleLoaded(store.get_with_full_text(&id)));
        });
    }

    pub(crate) fn push_sync(&self) {
        let Some(token) = self.token.clone() else { return };
        let base = self.base_url.trim_end_matches('/').to_string();
        let payload = serde_json::json!({
            "bookmarks": serde_json::to_value(&self.bookmarks).unwrap_or_default(),
            "recent_searches": self.recents,
        });
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::SyncDone(net::sync_push(&base, &token, payload)));
        });
    }

    pub(crate) fn do_auth(&mut self, register: bool) {
        if self.busy_auth {
            return;
        }
        self.busy_auth = true;
        self.auth_status = if register { "Creating account…" } else { "Signing in…" }.into();
        let base = self.base_url.trim_end_matches('/').to_string();
        let username = self.login_user.trim().to_string();
        let password = self.login_pass.clone();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::AuthDone(net::authenticate(
                &base, register, &username, &password,
            )));
        });
    }

    pub(crate) fn handle_msgs(&mut self, ctx: &eframe::egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::ImageLoaded(url, color_image) => {
                    self.pending_images.remove(&url);
                    let tex = ctx.load_texture(
                        "article-image",
                        color_image,
                        eframe::egui::TextureOptions::default(),
                    );
                    self.textures.insert(url, Some(tex));
                }
                Msg::ImageFailed(url) => {
                    self.pending_images.remove(&url);
                    self.textures.insert(url, None);
                }
                Msg::ArticleLoaded(article) => {
                    self.loading_article = false;
                    self.selected = article;
                }
                Msg::NewStory(text) => {
                    self.toasts.push((text, Instant::now()));
                }
                Msg::Refreshed => {}
                Msg::SyncDone(Ok(())) => {
                    self.auth_status = "Synced".into();
                }
                Msg::SyncDone(Err(e)) => {
                    self.auth_status = e;
                }
                Msg::AuthDone(Ok(ok)) => {
                    self.busy_auth = false;
                    self.token = Some(ok.token.clone());
                    self.auth_user = Some(ok.username.clone());
                    save_json(
                        "auth.json",
                        &AuthFile {
                            token: ok.token,
                            username: ok.username.clone(),
                            base_url: self.base_url.clone(),
                        },
                    );
                    // Merge pulled state: server items first, then locals.
                    let pulled: Vec<Article> = ok
                        .pulled_bookmarks
                        .iter()
                        .filter_map(|v| serde_json::from_value(v.clone()).ok())
                        .collect();
                    let pulled_ids: std::collections::HashSet<String> =
                        pulled.iter().map(|a| a.id.clone()).collect();
                    let mut merged = pulled;
                    for local in self.bookmarks.clone() {
                        if !pulled_ids.contains(&local.id) {
                            merged.push(local);
                        }
                    }
                    self.bookmarks = merged;
                    self.persist_bookmarks();

                    let mut recents = ok.pulled_recents.clone();
                    for r in self.recents.clone() {
                        if !recents.iter().any(|x| x.eq_ignore_ascii_case(&r)) {
                            recents.push(r);
                        }
                    }
                    recents.truncate(5);
                    self.recents = recents;
                    self.persist_recents();

                    self.auth_status = format!("Signed in as {} — syncing…", ok.username);
                    self.push_sync();
                }
                Msg::AuthDone(Err(e)) => {
                    self.busy_auth = false;
                    self.auth_status = e;
                }
            }
        }
        self.toasts
            .retain(|(_, at)| at.elapsed() < Duration::from_secs(10));
    }
}
