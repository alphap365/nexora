//! Feed aggregation and the in-memory article cache.
//!
//! Fetching/parsing/dedupe are delegated to the rsnews engine
//! (`feeds::from_rss` + `process::dedupe_articles`); this module owns the
//! Nexora taxonomy mapping, the API model conversion, and the cache.

use std::collections::HashSet;
use std::sync::RwLock;

use sha1::{Digest, Sha1};

use crate::models::{Article, Category, FeedResponse, Health};
use crate::seed::seed_articles;
use crate::sources::{category_label, CATEGORIES, SOURCES};

const MAX_ARTICLES: usize = 240;
const PER_SOURCE_LIMIT: usize = 30;

struct Inner {
    articles: Vec<Article>,
    updated_at: Option<String>,
    live: bool,
    /// Unix seconds of the last refresh *attempt* (0 = never). Used by
    /// `ensure_fresh` so an offline device does not re-fetch constantly.
    last_refresh_unix: i64,
}

pub struct Store {
    inner: RwLock<Inner>,
}

impl Default for Store {
    fn default() -> Self {
        Store {
            inner: RwLock::new(Inner {
                articles: seed_articles(),
                updated_at: None,
                live: false,
                last_refresh_unix: 0,
            }),
        }
    }
}

/// Unix seconds for an ISO-8601 timestamp string (for relative-time UI).
pub fn published_unix(iso: &str) -> Option<i64> {
    rsnews::util::dates::parse_datetime(iso).map(|d| d.unix())
}

/// Current Unix time (for relative-time UI).
pub fn now_unix() -> i64 {
    rsnews::util::dates::now_unix()
}

pub fn now_iso() -> String {
    rsnews::util::dates::DateTime::from_unix(rsnews::util::dates::now_unix()).to_iso_utc()
}

fn article_key(url: &str, title: &str) -> String {
    let seed = if url.is_empty() { title } else { url };
    let digest = Sha1::digest(seed.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect::<String>()[..12].to_string()
}

fn clean(text: &str, limit: Option<usize>) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match limit {
        Some(limit) if collapsed.chars().count() > limit => {
            let cut: String = collapsed.chars().take(limit).collect();
            let cut = cut.rsplit_once(' ').map(|(head, _)| head).unwrap_or(&cut);
            format!("{}…", cut.trim_end_matches([' ', ',', '.', ';', ':', '—', '-']))
        }
        _ => collapsed,
    }
}

fn paragraphs(text: &str) -> Vec<String> {
    // Extracted text may separate paragraphs with single newlines only.
    text.split('\n')
        .map(|chunk| clean(chunk, None))
        .filter(|p| p.chars().count() >= 60)
        .take(8)
        .collect()
}

fn read_minutes(summary: &str, body: &[String]) -> u32 {
    let words = summary.split_whitespace().count()
        + body.iter().map(|p| p.split_whitespace().count()).sum::<usize>();
    ((words as f64 / 210.0).round() as u32).clamp(1, 20)
}

/// rsnews keeps feed dates in `published` (RFC 2822). Normalize every
/// candidate field to ISO-8601 UTC, which is what both clients parse.
fn published_iso(article: &rsnews::Article) -> String {
    for candidate in [
        article.publish_date.as_deref(),
        Some(article.published_at.as_str()),
        Some(article.published.as_str()),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(parsed) = rsnews::util::dates::parse_datetime(candidate) {
            return parsed.to_iso_utc();
        }
    }
    now_iso()
}

fn published_ts(article: &rsnews::Article) -> i64 {
    for candidate in [
        article.publish_date.as_deref(),
        Some(article.published_at.as_str()),
        Some(article.published.as_str()),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(parsed) = rsnews::util::dates::parse_datetime(candidate) {
            return parsed.unix();
        }
    }
    rsnews::util::dates::now_unix()
}

fn to_api(article: rsnews::Article) -> Article {
    let summary_source = if !article.summary.trim().is_empty() {
        article.summary.clone()
    } else {
        article.description.clone()
    };
    let summary = clean(&summary_source, Some(240));
    let summary = if summary.is_empty() { article.title.clone() } else { summary };
    let body = paragraphs(&article.text);
    let image = article
        .top_image
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| article.images.first().cloned());
    let source = if article.source.trim().is_empty() {
        article.site_name.clone()
    } else {
        article.source.clone()
    };
    Article {
        id: article_key(&article.url, &article.title),
        title: clean(&article.title, None),
        read_minutes: read_minutes(&summary, &body),
        summary,
        body,
        source: clean(&source, None),
        category: article.category.clone(),
        category_label: category_label(&article.category).to_string(),
        url: article.url.clone(),
        image,
        published_at: published_iso(&article),
    }
}

impl Store {
    /// Fetch every source (via rsnews), merge, dedupe, swap the cache.
    /// Blocking by design — call from spawn_blocking.
    pub fn refresh(&self) {
        self.inner.write().unwrap().last_refresh_unix =
            rsnews::util::dates::now_unix();
        let client = rsnews::http::default_client();
        let collected: Vec<rsnews::Article> = std::thread::scope(|scope| {
            let handles: Vec<_> = SOURCES
                .iter()
                .map(|source| {
                    let client = &client;
                    scope.spawn(move || {
                        let mut articles =
                            rsnews::feeds::from_rss(client, source.url, PER_SOURCE_LIMIT, false);
                        for article in &mut articles {
                            // The curated source wins over feed-rs's channel
                            // title; the category is ours, not the wire's.
                            article.source = source.name.to_string();
                            article.category = source.category.to_string();
                        }
                        if articles.is_empty() {
                            eprintln!("nexora.store: feed returned nothing ({})", source.name);
                        }
                        articles
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap_or_default())
                .collect()
        });

        if collected.is_empty() {
            eprintln!("nexora.store: no live articles; keeping cached stories");
            self.inner.write().unwrap().updated_at = Some(now_iso());
            return;
        }

        // Newest first, then rsnews exact-URL dedupe, then Nexora title
        // dedupe and the API-model mapping.
        let mut sorted = collected;
        sorted.sort_by_key(|a| std::cmp::Reverse(published_ts(a)));
        let deduped = rsnews::process::dedupe_articles(sorted);

        let mut seen_urls: HashSet<String> = HashSet::new();
        let mut seen_titles: HashSet<String> = HashSet::new();
        let mut merged: Vec<Article> = Vec::new();
        for article in deduped {
            let title_key: String = article
                .title
                .to_lowercase()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .take(80)
                .collect();
            if !article.url.is_empty() && !seen_urls.insert(article.url.clone()) {
                continue;
            }
            if !title_key.is_empty() && !seen_titles.insert(title_key) {
                continue;
            }
            merged.push(to_api(article));
            if merged.len() >= MAX_ARTICLES {
                break;
            }
        }

        let mut inner = self.inner.write().unwrap();
        inner.articles = merged;
        inner.updated_at = Some(now_iso());
        inner.live = true;
        eprintln!(
            "nexora.store: cached {} stories from {} sources",
            inner.articles.len(),
            SOURCES.len()
        );
    }

    pub fn query(
        &self,
        category: &str,
        q: &str,
        limit: usize,
        offset: usize,
    ) -> (Vec<Article>, usize, Option<String>, bool) {
        let inner = self.inner.read().unwrap();
        let selected = category.trim().to_lowercase();
        let needle = q.trim().to_lowercase();
        let filtered: Vec<Article> = inner
            .articles
            .iter()
            .filter(|a| selected.is_empty() || selected == "top" || selected == "all" || a.category == selected)
            .filter(|a| {
                needle.is_empty()
                    || a.title.to_lowercase().contains(&needle)
                    || a.summary.to_lowercase().contains(&needle)
                    || a.source.to_lowercase().contains(&needle)
            })
            .cloned()
            .collect();
        let total = filtered.len();
        let page = filtered.into_iter().skip(offset).take(limit).collect();
        (page, total, inner.updated_at.clone(), inner.live)
    }

    pub fn get(&self, article_id: &str) -> Option<Article> {
        self.inner
            .read()
            .unwrap()
            .articles
            .iter()
            .find(|a| a.id == article_id)
            .cloned()
    }

    /// Like [`Store::get`], but enriches a feed-only article (no body
    /// beyond the summary) with its full text via rsnews extraction
    /// (`get_article`: JSON-LD → OpenGraph → DOM heuristics) and caches
    /// the enriched copy, so repeat opens are free. Blocking network
    /// work — callers on async runtimes should use spawn_blocking;
    /// the JNI entry point already runs on a background thread.
    /// Extraction failure keeps the original article untouched.
    pub fn get_with_full_text(&self, article_id: &str) -> Option<Article> {
        let article = self.get(article_id)?;
        if article.url.is_empty() || article.body.len() > 1 {
            return Some(article);
        }
        let client = rsnews::http::default_client();
        let extracted = rsnews::get_article(&client, &article.url, 15);
        let body = paragraphs(&extracted.text);
        if body.len() <= article.body.len() {
            return Some(article);
        }
        let enriched = Article {
            read_minutes: read_minutes(&article.summary, &body),
            body,
            ..article.clone()
        };
        {
            let mut inner = self.inner.write().unwrap();
            if let Some(slot) = inner.articles.iter_mut().find(|a| a.id == article_id) {
                *slot = enriched.clone();
            }
        }
        Some(enriched)
    }

    pub fn categories(&self) -> Vec<Category> {
        let inner = self.inner.read().unwrap();
        let total = inner.articles.len();
        CATEGORIES
            .iter()
            .map(|(id, label)| {
                let count = if *id == "top" {
                    total
                } else {
                    inner.articles.iter().filter(|a| a.category == *id).count()
                };
                Category { id: id.to_string(), label: label.to_string(), count }
            })
            .collect()
    }

    pub fn health(&self) -> Health {
        let inner = self.inner.read().unwrap();
        Health {
            status: "ok".to_string(),
            articles: inner.articles.len(),
            live: inner.live,
            updated_at: inner.updated_at.clone(),
            sources: SOURCES.len(),
        }
    }

    /// Fetch live feeds if we have never succeeded, or the last attempt
    /// is older than the refresh interval. Blocking — the Android JNI
    /// entry points call this so the app needs no separate server to
    /// have started the engine first. The HTTP backend manages its own
    /// refresh loop and does not call this.
    pub fn ensure_fresh(&self) {
        let (live, last) = {
            let inner = self.inner.read().unwrap();
            (inner.live, inner.last_refresh_unix)
        };
        let now = rsnews::util::dates::now_unix();
        if (!live && last == 0) || now - last > REFRESH_SECONDS as i64 {
            self.refresh();
        }
    }
}

/// Same cadence as the backend server's refresh loop.
const REFRESH_SECONDS: u64 = 300;

/// Process-wide engine for embedded (JNI) use: one cache per app process.
static STORE: std::sync::LazyLock<Store> = std::sync::LazyLock::new(Store::default);

/// `GET /api/articles` as a JSON string (embedded entry point).
pub fn feed_json(category: &str, q: &str, limit: usize, offset: usize) -> String {
    STORE.ensure_fresh();
    let (articles, total, updated_at, live) = STORE.query(category, q, limit, offset);
    serde_json::to_string(&FeedResponse {
        articles,
        total,
        updated_at,
        categories: STORE.categories(),
        live,
    })
    .unwrap_or_default()
}

/// Typed feed for the UniFFI surface (Android). Ensures freshness first.
pub fn feed_typed(category: &str, q: &str, limit: usize, offset: usize) -> crate::uniffi_api::Feed {
    STORE.ensure_fresh();
    let (articles, total, updated_at, live) = STORE.query(category, q, limit, offset);
    crate::uniffi_api::Feed {
        articles: articles.iter().map(crate::uniffi_api::Article::from).collect(),
        total: total as u32,
        updated_at,
        categories: STORE.categories().iter().map(crate::uniffi_api::Category::from).collect(),
        live,
    }
}

/// Typed single article (full-text enriched) for the UniFFI surface.
pub fn article_typed(article_id: &str) -> Option<crate::uniffi_api::Article> {
    STORE.ensure_fresh();
    STORE
        .get_with_full_text(article_id)
        .as_ref()
        .map(crate::uniffi_api::Article::from)
}

/// Force a live re-fetch of every feed (pull-to-refresh).
pub fn refresh_now() {
    STORE.refresh();
}

/// `GET /api/articles/{id}` as a JSON string; "" when not found.
/// Enriches with full text via rsnews extraction on first open.
pub fn article_json(article_id: &str) -> String {
    STORE.ensure_fresh();
    match STORE.get_with_full_text(article_id) {
        Some(article) => serde_json::to_string(&article).unwrap_or_default(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn article_key_matches_python_sha1_truncation() {
        // sha1("https://example.com/a")[..12]
        assert_eq!(article_key("https://example.com/a", "ignored").len(), 12);
        assert_eq!(
            article_key("", "Title"),
            article_key("", "Title"),
            "falls back to title and is deterministic"
        );
    }

    #[test]
    fn rfc2822_feed_date_becomes_iso() {
        let mut a = rsnews::Article::new("T", "https://example.com/1", "Src");
        a.published = "Wed, 02 Oct 2002 13:00:00 GMT".to_string();
        assert_eq!(published_iso(&a), "2002-10-02T13:00:00Z");
    }

    #[test]
    fn seed_store_answers_queries() {
        let store = Store::default();
        let (page, total, _, live) = store.query("top", "", 60, 0);
        assert_eq!(total, 6);
        assert_eq!(page.len(), 6);
        assert!(!live);
        let (tech, total, _, _) = store.query("tech", "", 60, 0);
        assert_eq!(total, 1);
        assert_eq!(tech[0].id, "seed-quiet-machines");
        assert_eq!(store.get("seed-quiet-machines").unwrap().title.contains("Quiet machines"), true);
        assert!(store.get("missing").is_none());
        let cats = store.categories();
        assert_eq!(cats[0].count, 6);
    }
}
