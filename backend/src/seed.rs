//! Offline fallback stories (src/seed.json, ported from the Python seed).
//! Served until the first successful live refresh, and kept whenever a
//! refresh finds no reachable feeds, so the app never opens empty.

use serde::Deserialize;

use crate::models::Article;
use crate::sources::category_label;

#[derive(Deserialize)]
struct SeedRaw {
    id: String,
    title: String,
    summary: String,
    #[serde(default)]
    body: Vec<String>,
    source: String,
    category: String,
    read_minutes: u32,
    hours_ago: f64,
}

pub fn seed_articles() -> Vec<Article> {
    let raw: Vec<SeedRaw> = serde_json::from_str(include_str!("seed.json"))
        .expect("seed.json is part of the repo and must parse");
    let now = rsnews::util::dates::now_unix();
    raw.into_iter()
        .map(|item| {
            let published = now - (item.hours_ago * 3600.0) as i64;
            Article {
                id: item.id,
                title: item.title,
                summary: item.summary,
                body: item.body,
                source: item.source,
                category_label: category_label(&item.category).to_string(),
                category: item.category,
                url: String::new(),
                image: None,
                published_at: rsnews::util::dates::DateTime::from_unix(published).to_iso_utc(),
                read_minutes: item.read_minutes,
            }
        })
        .collect()
}
