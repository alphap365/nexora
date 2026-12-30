//! API models — the contract between the Rust engine and every client
//! (the bundled web reader and the Kotlin/Compose app). Field names are
//! identical to the former Python API, so clients need no changes.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Category {
    pub id: String,
    pub label: String,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FeedResponse {
    pub articles: Vec<Article>,
    pub total: usize,
    pub updated_at: Option<String>,
    pub categories: Vec<Category>,
    pub live: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Health {
    pub status: String,
    pub articles: usize,
    pub live: bool,
    pub updated_at: Option<String>,
    pub sources: usize,
}
