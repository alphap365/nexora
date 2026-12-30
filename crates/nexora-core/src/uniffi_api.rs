//! UniFFI surface for the Android app (generated Kotlin bindings in
//! `dev.nexora.core`, from `libnexora_core.so` in library mode).
//!
//! Only the app-facing engine operations are exported, as typed
//! records — no hand-written JNI and no JSON crossing the boundary.
//! The Kotlin repository calls these off the main thread
//! (Dispatchers.IO); the first call fetches feeds on-device, later
//! calls serve the in-process cache (see `ensure_fresh`).

/// Mirror of `crate::models::Article` with UniFFI-friendly scalars.
#[derive(uniffi::Record, Clone, Debug)]
pub struct Article {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub body: Vec<String>,
    pub source: String,
    pub category: String,
    pub category_label: String,
    pub url: String,
    pub image: Option<String>,
    pub published_at: String,
    pub read_minutes: u32,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct Category {
    pub id: String,
    pub label: String,
    pub count: u32,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct Feed {
    pub articles: Vec<Article>,
    pub total: u32,
    pub updated_at: Option<String>,
    pub categories: Vec<Category>,
    pub live: bool,
}

impl From<&crate::models::Article> for Article {
    fn from(a: &crate::models::Article) -> Self {
        Article {
            id: a.id.clone(),
            title: a.title.clone(),
            summary: a.summary.clone(),
            body: a.body.clone(),
            source: a.source.clone(),
            category: a.category.clone(),
            category_label: a.category_label.clone(),
            url: a.url.clone(),
            image: a.image.clone(),
            published_at: a.published_at.clone(),
            read_minutes: a.read_minutes,
        }
    }
}

impl From<&crate::models::Category> for Category {
    fn from(c: &crate::models::Category) -> Self {
        Category {
            id: c.id.clone(),
            label: c.label.clone(),
            count: c.count as u32,
        }
    }
}

/// Current feed for a topic/search (ensures the cache is fresh first).
#[uniffi::export]
pub fn feed(category: String, query: String, limit: u32) -> Feed {
    crate::store::feed_typed(&category, &query, limit as usize, 0)
}

/// One story, with full text extracted via rsnews on first open.
#[uniffi::export]
pub fn article(id: String) -> Option<Article> {
    crate::store::article_typed(&id)
}

/// Force a live re-fetch of all feeds (pull-to-refresh).
#[uniffi::export]
pub fn refresh() {
    crate::store::refresh_now();
}
